//! A heads-up on Telegram or a webhook (Discord, Slack, ntfy, any JSON endpoint)
//! before a free provider runs dry, based on today's pace.

use crate::AppState;
use crate::usage::{DAY, day_of, now, secs_to_reset};
use serde_json::{Value, json};
use std::sync::Arc;

/// Projected seconds until `used` reaches `limit` at today's average pace.
pub fn eta_secs(used: u64, limit: u64, t: i64) -> Option<i64> {
    if used == 0 || used >= limit {
        return if used >= limit { Some(0) } else { None };
    }
    let elapsed = (t - day_of(t) * DAY).max(60) as f64;
    let rate = used as f64 / elapsed;
    Some(((limit - used) as f64 / rate) as i64)
}

/// Should we warn now? Past the threshold, or on pace to run out before midnight UTC
/// once a quarter of the quota is gone.
pub fn should_warn(used: u64, limit: u64, threshold_pct: u8, t: i64) -> bool {
    if limit == 0 {
        return false;
    }
    let share = used as f64 / limit as f64;
    if share * 100.0 >= threshold_pct as f64 {
        return true;
    }
    share >= 0.25 && eta_secs(used, limit, t).is_some_and(|e| e < secs_to_reset(t))
}

pub fn check_provider(st: &Arc<AppState>, name: &str) {
    if let Some(p) = st.providers.get(name) {
        check(st, name, name, p.daily_requests, p.daily_tokens);
    }
}

/// Warn once a day when the counter `counter` (shown as `label`) is close to its limits.
pub fn check(st: &AppState, counter: &str, label: &str, daily_requests: Option<u64>, daily_tokens: Option<u64>) {
    if !st.cfg.alerts.any_on() {
        return;
    }
    let t = now();
    let c = st.usage.provider(counter);
    let pct = st.cfg.alerts.threshold_percent;
    let checks = [("requests", c.requests, daily_requests), ("tokens", c.tokens, daily_tokens)];
    for (what, used, limit) in checks {
        let Some(limit) = limit else { continue };
        if !should_warn(used, limit, pct, t) || !st.usage.first_alert_today(&format!("provider:{counter}"), t) {
            continue;
        }
        let eta = eta_secs(used, limit, t).unwrap_or(0);
        let share = used as f64 * 100.0 / limit as f64;
        let text = format!(
            "⚠️ Tokenfair: {label} has used {used} of {limit} daily {what} ({share:.0}%). At this pace it runs out in about {} min.\n\
             ⚠️ Tokenfair: المزود {label} استعمل {used} من {limit} ({share:.0}%). بهذه السرعة تنفد حصته بعد حوالي {} دقيقة.",
            eta / 60,
            eta / 60
        );
        let detail = json!({ "provider": label, "limit": what, "used": used, "daily_limit": limit, "runs_out_in_seconds": eta });
        send(st, "near_limit", text, detail);
        return;
    }
}

pub fn all_busy(st: &Arc<AppState>) {
    let t = now();
    if st.cfg.alerts.any_on() && st.usage.first_alert_today(&format!("all-busy:{}", t / 3600), t) {
        send(
            st,
            "all_busy",
            "🚨 Tokenfair: every free provider is exhausted or failing; users are getting a 'try again' message.\n\
             🚨 Tokenfair: كل المزودين المجانيين متوقفون أو نفدت حصتهم، والمستخدمون يرون رسالة «حاول لاحقًا»."
                .to_string(),
            json!({}),
        );
    }
}

/// How a webhook URL wants its message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hook {
    Discord,
    Slack,
    Ntfy,
    /// JSON with `text` (Mattermost, Rocket.Chat, Zapier, n8n, your own server...).
    Json,
}

pub fn hook_kind(url: &str) -> Hook {
    let host = url.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let host = host.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("");
    if (host == "discord.com" || host == "discordapp.com" || host.ends_with(".discord.com")) && url.contains("/api/webhooks/") {
        Hook::Discord
    } else if host == "hooks.slack.com" {
        Hook::Slack
    } else if host == "ntfy.sh" || host.starts_with("ntfy.") {
        Hook::Ntfy
    } else {
        Hook::Json
    }
}

fn telegram(st: &AppState, text: &str) -> Option<reqwest::RequestBuilder> {
    let (Some(token), Some(chat)) = (&st.cfg.alerts.telegram_bot_token, &st.cfg.alerts.telegram_chat_id) else {
        return None;
    };
    let body = json!({ "chat_id": chat, "text": text });
    Some(
        st.http
            .post(format!("https://api.telegram.org/bot{token}/sendMessage"))
            .header("content-type", "application/json")
            .body(body.to_string()),
    )
}

fn webhook(st: &AppState, event: &str, text: &str, detail: &Value) -> Option<reqwest::RequestBuilder> {
    let url = st.cfg.alerts.webhook_url.as_deref()?;
    let req = st.http.post(url);
    Some(match hook_kind(url) {
        Hook::Discord => req.header("content-type", "application/json").body(json!({ "content": text }).to_string()),
        Hook::Slack => req.header("content-type", "application/json").body(json!({ "text": text }).to_string()),
        Hook::Ntfy => req.header("title", "Tokenfair").header("tags", "warning").body(text.to_string()),
        Hook::Json => {
            let mut body = json!({ "source": "tokenfair", "event": event, "text": text });
            if let (Some(b), Some(d)) = (body.as_object_mut(), detail.as_object()) {
                b.extend(d.clone());
            }
            req.header("content-type", "application/json").body(body.to_string())
        }
    })
}

async fn deliver(req: reqwest::RequestBuilder) -> Result<(), String> {
    let wait = std::time::Duration::from_secs(15);
    match tokio::time::timeout(wait, req.send()).await {
        Err(_) => Err("timeout".into()),
        Ok(Err(e)) => Err(e.without_url().to_string()),
        Ok(Ok(r)) if r.status().is_success() => Ok(()),
        Ok(Ok(r)) => Err(format!("HTTP {}", r.status().as_u16())),
    }
}

fn send(st: &AppState, event: &str, text: String, detail: Value) {
    for (name, req) in [("telegram", telegram(st, &text)), ("webhook", webhook(st, event, &text, &detail))] {
        let Some(req) = req else { continue };
        tokio::spawn(async move {
            if let Err(e) = deliver(req).await {
                eprintln!("[tokenfair] {name} alert failed: {e}");
            }
        });
    }
}

/// Send a test message to every alert channel and say how each went.
pub async fn test(st: &AppState) -> Vec<(&'static str, Result<(), String>)> {
    let text = "✅ Tokenfair: alerts work. You will get a message here when a free provider is about to run out for the day.\n\
                ✅ Tokenfair: التنبيهات تعمل. ستصلك رسالة هنا حين يقترب مزوّد مجاني من نفاد حصته اليومية."
        .to_string();
    let mut out = Vec::new();
    for (name, req) in [("telegram", telegram(st, &text)), ("webhook", webhook(st, "test", &text, &json!({})))] {
        if let Some(req) = req {
            out.push((name, deliver(req).await));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_on_threshold_or_fast_pace() {
        let midnight = 1_800_057_600 - 1_800_057_600 % DAY;
        // 30% used one hour after midnight: on pace to run out long before reset.
        assert!(should_warn(300, 1000, 80, midnight + 3600));
        // 30% used at 20:00: fine.
        assert!(!should_warn(300, 1000, 80, midnight + 20 * 3600));
        // Threshold reached.
        assert!(should_warn(800, 1000, 80, midnight + 23 * 3600));
        assert_eq!(eta_secs(500, 1000, midnight + 3600), Some(3600));
    }

    #[test]
    fn webhook_kinds() {
        assert_eq!(hook_kind("https://discord.com/api/webhooks/1/abc"), Hook::Discord);
        assert_eq!(hook_kind("https://hooks.slack.com/services/T/B/X"), Hook::Slack);
        assert_eq!(hook_kind("https://ntfy.sh/my-tokenfair"), Hook::Ntfy);
        assert_eq!(hook_kind("https://ntfy.example.com/alerts"), Hook::Ntfy);
        assert_eq!(hook_kind("https://example.com/discord.com/api/webhooks/1"), Hook::Json);
        assert_eq!(hook_kind("https://hooks.slack.com.evil.io/x"), Hook::Json);
    }
}

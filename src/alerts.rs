//! Telegram heads-up before a free provider runs dry, based on today's pace.

use crate::AppState;
use crate::usage::{DAY, day_of, now, secs_to_reset};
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
    let Some(p) = st.providers.get(name) else { return };
    let (Some(_), Some(_)) = (&st.cfg.alerts.telegram_bot_token, &st.cfg.alerts.telegram_chat_id) else {
        return;
    };
    let t = now();
    let c = st.usage.provider(name);
    let pct = st.cfg.alerts.threshold_percent;
    let checks = [("requests", c.requests, p.daily_requests), ("tokens", c.tokens, p.daily_tokens)];
    for (what, used, limit) in checks {
        let Some(limit) = limit else { continue };
        if !should_warn(used, limit, pct, t) || !st.usage.first_alert_today(&format!("provider:{name}"), t) {
            continue;
        }
        let eta = eta_secs(used, limit, t).unwrap_or(0);
        let text = format!(
            "⚠️ Tokenfair: {name} has used {used} of {limit} daily {what} ({:.0}%). At this pace it runs out in about {} min.\n\
             ⚠️ Tokenfair: المزود {name} استعمل {used} من {limit} ({:.0}%). بهذه السرعة تنفد حصته بعد حوالي {} دقيقة.",
            used as f64 * 100.0 / limit as f64,
            eta / 60,
            used as f64 * 100.0 / limit as f64,
            eta / 60
        );
        send(st, text);
        return;
    }
}

pub fn all_busy(st: &Arc<AppState>) {
    let t = now();
    if st.usage.first_alert_today(&format!("all-busy:{}", t / 3600), t) {
        send(
            st,
            "🚨 Tokenfair: every free provider is exhausted or failing; users are getting a 'try again' message.\n\
             🚨 Tokenfair: كل المزودين المجانيين متوقفون أو نفدت حصتهم، والمستخدمون يرون رسالة «حاول لاحقًا»."
                .to_string(),
        );
    }
}

fn send(st: &Arc<AppState>, text: String) {
    let (Some(token), Some(chat)) = (st.cfg.alerts.telegram_bot_token.clone(), st.cfg.alerts.telegram_chat_id.clone())
    else {
        return;
    };
    let http = st.http.clone();
    tokio::spawn(async move {
        let body = serde_json::json!({ "chat_id": chat, "text": text });
        let url = format!("https://api.telegram.org/bot{token}/sendMessage");
        let res = http
            .post(url)
            .header("content-type", "application/json")
            .body(body.to_string())
            .send()
            .await;
        if let Err(e) = res {
            eprintln!("[tokenfair] telegram alert failed: {}", e.without_url());
        }
    });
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
}

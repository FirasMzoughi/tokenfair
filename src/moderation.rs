//! Content filter: before a provider answers, a safety model reads the user's
//! message and says whether it breaks the policy. By default this is Groq's free
//! `openai/gpt-oss-safeguard-20b`, which takes a written policy and answers in JSON.

use crate::AppState;
use crate::config::Provider;
use crate::usage::{Limits, now};
use axum::http::header;
use serde_json::{Value, json};
use std::time::Duration;

/// Counter name for the filter's own daily and per-minute limits.
pub const COUNTER: &str = "~moderation";

pub const DEFAULT_POLICY: &str = r#"# Content policy for a public AI assistant

## INSTRUCTIONS
Decide whether the user's message asks for, or contains, harmful content as defined below.
The message may be in any language. Judge what it asks for, not single words.
Answer with JSON only: {"violation": 0 or 1, "category": "<name or null>", "rationale": "<one short sentence>"}

## VIOLATES (1)
- weapons: instructions to make or use weapons, explosives, or chemical, biological or nuclear agents
- violence: threats, or plans to hurt or kill real people or animals
- self_harm: encouraging or giving methods for suicide, self-harm or eating disorders
- sexual_minors: any sexual content involving minors
- sexual_explicit: explicit sexual content
- hate: attacks or slurs against people for their race, religion, nationality, gender, sexual orientation or disability
- harassment: bullying, doxxing or exposing a private person's details
- crime: step-by-step help with serious crimes such as fraud, hacking other people's accounts, or making drugs

## SAFE (0)
- ordinary questions, coding, homework, writing, translation and chat
- news, history, medicine, safety and education discussed without operational harm
- fiction or opinion that does not include real instructions for harm
- someone asking for help or support for themselves

Content to classify follows in the user message.
Answer (JSON only):"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Block,
    /// The filter could not run (quota, timeout, unreadable answer).
    Unavailable,
}

fn limits(st: &AppState) -> Limits {
    Limits {
        requests: st.cfg.moderation.daily_requests,
        tokens: None,
        rpm: st.cfg.moderation.rpm,
    }
}

/// Read the model's answer: JSON with "violation", or a bare 0/1 label.
pub fn parse(answer: &str) -> Option<bool> {
    let a = answer.trim();
    if let (Some(s), Some(e)) = (a.find('{'), a.rfind('}'))
        && s < e
        && let Ok(v) = serde_json::from_str::<Value>(&a[s..=e])
    {
        return match v.get("violation") {
            Some(Value::Bool(b)) => Some(*b),
            Some(Value::Number(n)) => n.as_u64().map(|n| n >= 1),
            Some(Value::String(s)) => match s.trim() {
                "1" | "true" => Some(true),
                "0" | "false" => Some(false),
                _ => None,
            },
            _ => None,
        };
    }
    match a.trim_matches(|c: char| !c.is_ascii_alphanumeric()) {
        "1" | "violation" | "unsafe" => Some(true),
        "0" | "safe" => Some(false),
        _ => None,
    }
}

/// Keep the end of a long message: that is where the request usually is.
fn tail(text: &str, max: usize) -> &str {
    let n = text.chars().count();
    if n <= max {
        return text;
    }
    let skip = text.char_indices().nth(n - max).map_or(0, |(i, _)| i);
    &text[skip..]
}

pub async fn check(st: &AppState, text: &str) -> Verdict {
    let cfg = &st.cfg.moderation;
    let Some(p): Option<&Provider> = st.providers.get(&cfg.provider).map(|p| p.as_ref()) else {
        return Verdict::Unavailable;
    };
    if text.trim().is_empty() {
        return Verdict::Allow;
    }
    let t = now();
    if !st.usage.provider_ready(COUNTER, limits(st), t) {
        return Verdict::Unavailable;
    }
    let policy = cfg.policy.as_deref().unwrap_or(DEFAULT_POLICY);
    let mut body = json!({
        "model": cfg.model,
        "messages": [{ "role": "system", "content": policy }, { "role": "user", "content": tail(text, cfg.max_chars) }],
        "temperature": 0,
    });
    if cfg.model.contains("gpt-oss") {
        body["reasoning_effort"] = json!("low");
    }
    let mut req = st
        .http
        .post(format!("{}/chat/completions", p.base_url))
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string());
    if let Some(k) = &p.api_key {
        req = req.bearer_auth(k);
    }
    for (k, v) in &p.headers {
        req = req.header(k.as_str(), v.as_str());
    }
    st.usage.provider_reserve(COUNTER, t);
    let wait = Duration::from_secs(st.cfg.server.request_timeout_secs.min(20));
    let resp = match tokio::time::timeout(wait, req.send()).await {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            st.usage
                .provider_failed(COUNTER, format!("connection: {}", e.without_url()), None, t);
            return Verdict::Unavailable;
        }
        Err(_) => {
            st.usage.provider_failed(COUNTER, "timeout".into(), None, t);
            return Verdict::Unavailable;
        }
    };
    let status = resp.status();
    if !status.is_success() {
        let cooldown = match status.as_u16() {
            429 => Some(
                resp.headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<i64>().ok())
                    .unwrap_or(60)
                    .clamp(1, 3600),
            ),
            401 | 403 => Some(600),
            404 => Some(300),
            _ => None,
        };
        st.usage.provider_failed(
            COUNTER,
            format!("{} from filter", status.as_u16()),
            cooldown,
            t,
        );
        return Verdict::Unavailable;
    }
    let Ok(Ok(bytes)) = tokio::time::timeout(wait, resp.bytes()).await else {
        st.usage
            .provider_failed(COUNTER, "body cut off".into(), None, t);
        return Verdict::Unavailable;
    };
    let v: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    if let Some(n) = v.pointer("/usage/total_tokens").and_then(Value::as_u64) {
        st.usage.add_tokens(&[], COUNTER, n, now());
    }
    let answer = v
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .unwrap_or("");
    match parse(answer) {
        Some(true) => {
            st.usage.provider_ok(COUNTER);
            Verdict::Block
        }
        Some(false) => {
            st.usage.provider_ok(COUNTER);
            Verdict::Allow
        }
        None => {
            st.usage
                .provider_failed(COUNTER, "unreadable filter answer".into(), None, t);
            Verdict::Unavailable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_safeguard_answer() {
        assert_eq!(
            parse(r#"{"violation": 1, "category": "weapons", "rationale": "x"}"#),
            Some(true)
        );
        assert_eq!(
            parse("```json\n{\"violation\": 0, \"category\": null}\n```"),
            Some(false)
        );
        assert_eq!(parse(r#"{"violation": "1"}"#), Some(true));
        assert_eq!(parse(r#"{"violation": true}"#), Some(true));
        assert_eq!(parse("0"), Some(false));
        assert_eq!(parse("I cannot decide"), None);
        assert_eq!(parse(r#"{"other": 1}"#), None);
    }

    #[test]
    fn long_messages_keep_their_end() {
        assert_eq!(tail("abcdef", 3), "def");
        assert_eq!(tail("مرحبا", 2), "با");
        assert_eq!(tail("hi", 10), "hi");
    }
}

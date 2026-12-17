//! Answer cache: when someone asks exactly what was already asked (same app,
//! same messages, same settings), send the saved answer instead of spending
//! a provider's free quota again. Memory only; nothing is written to disk.

use bytes::Bytes;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// 128 bits from two independently seeded hashers, so a collision is not a concern.
pub type CacheKey = (u64, u64);

#[derive(Clone)]
pub struct Hit {
    pub provider: String,
    pub body: Bytes,
}

struct Entry {
    at: i64,
    provider: String,
    body: Bytes,
}

pub struct Cache {
    ttl: i64,
    max_entries: usize,
    max_bytes: usize,
    seeds: (RandomState, RandomState),
    map: Mutex<HashMap<CacheKey, Entry>>,
    pub hits: AtomicU64,
    pub stores: AtomicU64,
}

/// Fields that change how an answer is delivered, not what it says.
const IGNORED: [&str; 3] = ["stream", "stream_options", "user"];

impl Cache {
    pub fn new(cfg: &crate::config::Cache) -> Self {
        Self {
            ttl: cfg.ttl_secs.min(i64::MAX as u64) as i64,
            max_entries: cfg.max_entries,
            max_bytes: cfg.max_answer_bytes,
            seeds: (RandomState::new(), RandomState::new()),
            map: Mutex::new(HashMap::new()),
            hits: AtomicU64::new(0),
            stores: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<CacheKey, Entry>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Key for one app's request. `body` is the request as it will be sent
    /// (after the style prompt and output cap), before the model is rewritten.
    pub fn key(&self, app: &str, body: &Value) -> CacheKey {
        let mut b = body.clone();
        if let Some(o) = b.as_object_mut() {
            for f in IGNORED {
                o.remove(f);
            }
            // No model and "auto" both mean "any provider".
            if o.get("model")
                .and_then(Value::as_str)
                .is_some_and(|m| m.trim().is_empty() || m == "auto")
            {
                o.remove("model");
            }
        }
        // serde_json keeps object keys sorted, so equal requests give equal text.
        let text = format!("{app}\u{0}{b}");
        (self.seeds.0.hash_one(&text), self.seeds.1.hash_one(&text))
    }

    pub fn get(&self, k: CacheKey, now: i64) -> Option<Hit> {
        let mut g = self.lock();
        match g.get(&k) {
            Some(e) if now - e.at < self.ttl => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                Some(Hit {
                    provider: e.provider.clone(),
                    body: e.body.clone(),
                })
            }
            Some(_) => {
                g.remove(&k);
                None
            }
            None => None,
        }
    }

    /// Save a finished, non-streamed answer if it is worth keeping.
    pub fn put(&self, k: CacheKey, provider: &str, body: Bytes, now: i64) {
        if body.len() > self.max_bytes || !worth_keeping(&body) {
            return;
        }
        let mut g = self.lock();
        if g.len() >= self.max_entries && !g.contains_key(&k) {
            let ttl = self.ttl;
            g.retain(|_, e| now - e.at < ttl);
            while g.len() >= self.max_entries {
                let Some(oldest) = g.iter().min_by_key(|(_, e)| e.at).map(|(k, _)| *k) else {
                    break;
                };
                g.remove(&oldest);
            }
        }
        g.insert(
            k,
            Entry {
                at: now,
                provider: provider.to_string(),
                body,
            },
        );
        self.stores.fetch_add(1, Ordering::Relaxed);
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Only plain, complete text answers: no tool calls, not cut off by max_tokens.
fn worth_keeping(body: &[u8]) -> bool {
    let Ok(v) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let Some(choices) = v.get("choices").and_then(Value::as_array) else {
        return false;
    };
    if choices.len() != 1 {
        return false;
    }
    let c = &choices[0];
    let text_ok = c
        .pointer("/message/content")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty());
    let no_tools = c.pointer("/message/tool_calls").is_none_or(Value::is_null);
    let finished = c
        .get("finish_reason")
        .and_then(Value::as_str)
        .is_none_or(|f| f == "stop");
    text_ok && no_tools && finished
}

/// A stored answer replayed as a server-sent event stream, for `stream: true` requests.
pub fn as_stream(body: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let text = v.pointer("/choices/0/message/content")?.as_str()?;
    let model = v.get("model").cloned().unwrap_or(json!("tokenfair"));
    let created = v.get("created").cloned().unwrap_or(json!(0));
    let chunk = |delta: Value, finish: Value| {
        json!({ "id": "tokenfair-cache", "object": "chat.completion.chunk", "created": created, "model": model,
                "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }] })
    };
    Some(format!(
        "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
        chunk(json!({ "role": "assistant", "content": text }), Value::Null),
        chunk(json!({}), json!("stop"))
    ))
}

/// A complete chat answer built from a finished stream, so it can be cached.
pub fn from_stream(model: &str, text: &str, total_tokens: u64, now: i64) -> Bytes {
    Bytes::from(
        json!({ "id": "tokenfair-cache", "object": "chat.completion", "created": now, "model": model,
                "choices": [{ "index": 0, "message": { "role": "assistant", "content": text }, "finish_reason": "stop" }],
                "usage": { "total_tokens": total_tokens } })
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(max: usize) -> Cache {
        Cache::new(&crate::config::Cache {
            enabled: true,
            ttl_secs: 60,
            max_entries: max,
            max_answer_bytes: 4096,
        })
    }

    fn answer(text: &str) -> Bytes {
        Bytes::from(
            json!({"choices": [{"index": 0, "message": {"role": "assistant", "content": text}, "finish_reason": "stop"}]})
                .to_string(),
        )
    }

    #[test]
    fn same_question_same_key_stream_flag_ignored() {
        let c = cache(10);
        let a = json!({"model": "auto", "messages": [{"role": "user", "content": "hi"}]});
        let b = json!({"messages": [{"role": "user", "content": "hi"}], "model": "auto", "stream": true});
        assert_eq!(c.key("app", &a), c.key("app", &b));
        assert_ne!(
            c.key("app", &a),
            c.key("other-app", &a),
            "apps never share answers"
        );
        let t = json!({"model": "auto", "temperature": 0.2, "messages": [{"role": "user", "content": "hi"}]});
        assert_ne!(c.key("app", &a), c.key("app", &t));
    }

    #[test]
    fn expires_and_evicts_oldest() {
        let c = cache(2);
        c.put((1, 1), "p", answer("one"), 100);
        c.put((2, 2), "p", answer("two"), 101);
        c.put((3, 3), "p", answer("three"), 102);
        assert_eq!(c.len(), 2);
        assert!(c.get((1, 1), 103).is_none(), "oldest went first");
        assert_eq!(c.get((3, 3), 103).unwrap().provider, "p");
        assert!(c.get((3, 3), 102 + 60).is_none(), "expired after ttl");
    }

    #[test]
    fn skips_cut_off_tool_and_empty_answers() {
        let c = cache(10);
        let cut = json!({"choices": [{"message": {"content": "half"}, "finish_reason": "length"}]})
            .to_string();
        let tool = json!({"choices": [{"message": {"content": "x", "tool_calls": [{}]}, "finish_reason": "stop"}]}).to_string();
        c.put((1, 1), "p", Bytes::from(cut), 1);
        c.put((2, 2), "p", Bytes::from(tool), 1);
        c.put((3, 3), "p", answer("  "), 1);
        assert!(c.is_empty());
    }

    #[test]
    fn replays_as_stream() {
        let s = as_stream(&answer("hello")).unwrap();
        assert!(s.contains("\"content\":\"hello\"") && s.ends_with("data: [DONE]\n\n"));
    }
}

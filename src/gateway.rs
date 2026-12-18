//! `POST /v1/chat/completions`: check the caller's share, then try free
//! providers in order until one answers. Streaming is passed straight through.

use crate::auth::{self, Caller};
use crate::cache::{self, CacheKey};
use crate::config::{OnUnavailable, Provider, QuotaReply};
use crate::moderation::{self, Verdict};
use crate::i18n::{self, Lang, Msg};
use crate::usage::{Denied, Limits, now, secs_to_reset};
use crate::{AppState, alerts};
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const EXPOSE: &str =
    "x-tokenfair-provider, x-tokenfair-requests-remaining, x-tokenfair-tokens-remaining, x-tokenfair-cache, x-tokenfair-own-key, retry-after";

/// Add CORS headers when the request came from an origin a browser key allows.
pub fn cors(resp: &mut Response, origin: Option<&str>) {
    if let Some(o) = origin.and_then(|o| HeaderValue::from_str(o).ok()) {
        let h = resp.headers_mut();
        h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, o);
        h.insert(header::VARY, HeaderValue::from_static("Origin"));
        h.insert(header::ACCESS_CONTROL_EXPOSE_HEADERS, HeaderValue::from_static(EXPOSE));
    }
}

/// UTC timestamp as `2026-12-14T00:00:00Z`.
pub fn iso(t: i64) -> String {
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", secs / 3600, secs % 3600 / 60, secs % 60)
}

pub fn json_response(status: StatusCode, v: &Value) -> Response {
    let mut r = Response::new(Body::from(v.to_string()));
    *r.status_mut() = status;
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json; charset=utf-8"));
    r
}

pub fn error_response(status: StatusCode, msg: Msg, lang: Lang, wait: Option<i64>) -> Response {
    let mut body = json!({ "error": {
        "message": i18n::text(msg, lang, wait),
        "type": "tokenfair_error",
        "code": msg.code(),
        "lang": lang.code(),
    }});
    if let Some(w) = wait {
        body["error"]["retry_after_seconds"] = json!(w);
        body["error"]["resets_at"] = json!(iso(now() + w));
    }
    let mut r = json_response(status, &body);
    if let Some(w) = wait {
        r.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(w.max(1)));
    }
    r
}

/// A normal chat answer whose text is a notice (quota, content filter),
/// for keys with `quota_reply = "message"`.
fn notice_as_reply(id: &str, msg: Msg, lang: Lang, wait: Option<i64>, stream: bool) -> Response {
    let text = i18n::text(msg, lang, wait);
    let created = now();
    let mut meta = json!({ "code": msg.code() });
    if let Some(w) = wait {
        meta["retry_after_seconds"] = json!(w);
        meta["resets_at"] = json!(iso(created + w));
    }

    if stream {
        let chunk = |delta: Value, finish: Value| {
            json!({ "id": id, "object": "chat.completion.chunk", "created": created,
                    "model": "tokenfair", "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }],
                    "tokenfair": meta })
        };
        let sse = format!(
            "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
            chunk(json!({ "role": "assistant", "content": text }), Value::Null),
            chunk(json!({}), json!("stop"))
        );
        let mut r = Response::new(Body::from(sse));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
        r
    } else {
        json_response(
            StatusCode::OK,
            &json!({ "id": id, "object": "chat.completion", "created": created, "model": "tokenfair",
                     "choices": [{ "index": 0, "message": { "role": "assistant", "content": text }, "finish_reason": "stop" }],
                     "usage": { "prompt_tokens": 0, "completion_tokens": 0, "total_tokens": 0 },
                     "tokenfair": meta }),
        )
    }
}

fn quota_as_reply(msg: Msg, lang: Lang, wait: i64, stream: bool) -> Response {
    let mut r = notice_as_reply("tokenfair-quota", msg, lang, Some(wait), stream);
    r.headers_mut().insert("x-tokenfair-quota", HeaderValue::from_static("exceeded"));
    r
}

/// Text of all messages, for language detection and token estimates.
fn message_text(body: &Value) -> (String, String) {
    let mut all = String::new();
    let mut last_user = String::new();
    if let Some(msgs) = body.get("messages").and_then(Value::as_array) {
        for m in msgs {
            let mut t = String::new();
            match m.get("content") {
                Some(Value::String(s)) => t.push_str(s),
                Some(Value::Array(parts)) => {
                    for p in parts {
                        if let Some(s) = p.get("text").and_then(Value::as_str) {
                            t.push_str(s);
                            t.push(' ');
                        }
                    }
                }
                _ => {}
            }
            if m.get("role").and_then(Value::as_str) == Some("user") {
                last_user = t.clone();
            }
            all.push_str(&t);
            all.push('\n');
        }
    }
    (all, last_user)
}

/// Rough token count when a provider does not report usage (~4 characters per token).
pub fn estimate_tokens(chars: usize) -> u64 {
    (chars as u64).div_ceil(4)
}

pub(crate) fn pick_lang(st: &AppState, h: &HeaderMap, last_user: &str) -> Lang {
    h.get("x-tokenfair-lang")
        .and_then(|v| v.to_str().ok())
        .and_then(Lang::parse)
        .or_else(|| h.get(header::ACCEPT_LANGUAGE).and_then(|v| v.to_str().ok()).and_then(Lang::from_accept_language))
        .or_else(|| i18n::is_mostly_arabic(last_user).then_some(Lang::Ar))
        .or_else(|| Lang::parse(&st.cfg.server.default_lang))
        .unwrap_or(Lang::En)
}

/// Ordered providers for a requested model name.
/// `app_route` is the calling key's own route; it replaces `default` (and `arabic`).
pub fn candidates(st: &AppState, model: &str, arabic: bool, app_route: Option<&str>) -> Vec<Arc<Provider>> {
    let route = |name: &str| st.cfg.routes.get(name).filter(|r| !r.is_empty());
    let default = match app_route.and_then(route) {
        Some(r) => Some(r),
        None if arabic => route("arabic").or_else(|| route("default")),
        None => route("default"),
    };
    let mut names: Vec<String> = Vec::new();
    match model {
        "" | "auto" | "tokenfair" | "default" => names.extend(default.cloned().unwrap_or_default()),
        m if route(m).is_some() => names.extend(route(m).cloned().unwrap_or_default()),
        m if st.providers.get(m).is_some_and(|p| p.enabled) => {
            names.push(m.to_string());
            names.extend(default.cloned().unwrap_or_default());
        }
        _ => names.extend(default.cloned().unwrap_or_default()),
    }
    let mut seen = std::collections::HashSet::new();
    names
        .into_iter()
        .filter(|n| seen.insert(n.clone()))
        .filter_map(|n| st.providers.get(&n).cloned())
        .filter(|p| p.enabled)
        .collect()
}

fn provider_limits(p: &Provider) -> Limits {
    Limits { requests: p.daily_requests, tokens: p.daily_tokens, rpm: p.rpm }
}

enum Attempt {
    Done(reqwest::Response),
    /// The client's own request was bad: pass the provider's answer through.
    Reject(StatusCode, Bytes),
    Next,
}

async fn try_provider(st: &AppState, p: &Provider, body: &[u8]) -> Attempt {
    let t = now();
    let mut req = st
        .http
        .post(format!("{}/chat/completions", p.base_url))
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_vec());
    if let Some(k) = &p.api_key {
        req = req.bearer_auth(k);
    }
    for (k, v) in &p.headers {
        req = req.header(k.as_str(), v.as_str());
    }
    st.usage.provider_reserve(&p.name, t);
    let wait = Duration::from_secs(st.cfg.server.request_timeout_secs);
    let resp = match tokio::time::timeout(wait, req.send()).await {
        Err(_) => {
            st.usage.provider_failed(&p.name, "timeout".into(), None, t);
            return Attempt::Next;
        }
        Ok(Err(e)) => {
            st.usage.provider_failed(&p.name, format!("connection: {}", e.without_url()), None, t);
            return Attempt::Next;
        }
        Ok(Ok(r)) => r,
    };
    let status = resp.status();
    if status.is_success() {
        return Attempt::Done(resp);
    }
    let code = status.as_u16();
    if rest_after_error(st, &p.name, code, resp.headers(), t) {
        return Attempt::Next;
    }
    st.usage.provider_ok(&p.name);
    let bytes = resp.bytes().await.unwrap_or_default();
    Attempt::Reject(StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST), bytes)
}

/// After an error answer: rest the provider (counter `name`) for a while and return
/// true to try the next one, or return false when the request itself was bad.
pub(crate) fn rest_after_error(st: &AppState, name: &str, code: u16, h: &HeaderMap, t: i64) -> bool {
    match code {
        429 => {
            let retry = h
                .get(header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<i64>().ok())
                .unwrap_or(60)
                .clamp(1, 3600);
            st.usage.provider_failed(name, "429 quota or rate limit".into(), Some(retry), t);
        }
        401 | 403 => st.usage.provider_failed(name, format!("{code}: key refused"), Some(600), t),
        404 => st.usage.provider_failed(name, "404: model or URL not found".into(), Some(300), t),
        408 | 500..=599 => st.usage.provider_failed(name, format!("{code} from provider"), None, t),
        _ => return false,
    }
    true
}

/// Counts tokens of a streamed answer and records them when the stream ends,
/// even if the user closes the page halfway.
struct StreamMeter {
    st: Arc<AppState>,
    ids: Vec<String>,
    provider: String,
    prompt_tokens: u64,
    completion_chars: usize,
    reported: Option<u64>,
    buf: Vec<u8>,
    /// Where to save the answer once the stream finishes cleanly.
    cache: Option<(CacheKey, String)>,
    text: String,
    finished: bool,
    unfit: bool,
}

impl StreamMeter {
    fn feed(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
        while let Some(pos) = self.buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = self.buf.drain(..=pos).collect();
            let Ok(line) = std::str::from_utf8(&line) else { continue };
            let Some(data) = line.trim().strip_prefix("data:") else { continue };
            let data = data.trim();
            if data == "[DONE]" {
                self.finished = true;
                continue;
            }
            if data.is_empty() {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(data) {
                if let Some(n) = v.pointer("/usage/total_tokens").and_then(Value::as_u64) {
                    self.reported = Some(n);
                }
                if let Some(s) = v.pointer("/choices/0/delta/content").and_then(Value::as_str) {
                    self.completion_chars += s.chars().count();
                    if self.cache.is_some() {
                        self.text.push_str(s);
                    }
                }
                if v.pointer("/choices/0/delta/tool_calls").is_some_and(|t| !t.is_null()) {
                    self.unfit = true;
                }
                match v.pointer("/choices/0/finish_reason").and_then(Value::as_str) {
                    Some("stop") => self.finished = true,
                    Some(_) => self.unfit = true,
                    None => {}
                }
            }
        }
        if self.buf.len() > 256 * 1024 {
            self.buf.clear();
        }
    }
}

impl Drop for StreamMeter {
    fn drop(&mut self) {
        let tokens = self.reported.unwrap_or(self.prompt_tokens + estimate_tokens(self.completion_chars));
        self.st.usage.add_tokens(&self.ids, &self.provider, tokens, now());
        alerts::check_provider(&self.st, &self.provider);
        if let Some((key, model)) = self.cache.take()
            && self.finished && !self.unfit && !self.text.trim().is_empty() {
            let body = cache::from_stream(&model, &self.text, tokens, now());
            self.st.cache.put(key, &self.provider, body, now());
        }
    }
}

pub(crate) fn remaining_headers(resp: &mut Response, st: &AppState, caller: &Caller) {
    let (id, lim) = &caller.scopes[0];
    let used = st.usage.user(id);
    let h = resp.headers_mut();
    if let Some(l) = lim.requests {
        h.insert("x-tokenfair-requests-remaining", HeaderValue::from(l.saturating_sub(used.requests)));
    }
    if let Some(l) = lim.tokens {
        h.insert("x-tokenfair-tokens-remaining", HeaderValue::from(l.saturating_sub(used.tokens)));
    }
}

pub(crate) fn header_str<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(name).and_then(|v| v.to_str().ok()).map(str::trim).filter(|s| !s.is_empty())
}

/// Put the style prompt in front of the conversation: merged into the app's own
/// first system message when there is one, so providers that accept a single
/// system message still work.
pub fn apply_style(body: &mut Value, style: Option<&str>) {
    let Some(style) = style else { return };
    let Some(msgs) = body.get_mut("messages").and_then(Value::as_array_mut) else { return };
    if let Some(first) = msgs.first_mut()
        && first.get("role").and_then(Value::as_str) == Some("system")
        && let Some(Value::String(s)) = first.get_mut("content") {
        *s = format!("{style}\n\n{s}");
        return;
    }
    msgs.insert(0, json!({ "role": "system", "content": style }));
}

/// The client asked for a fresh answer.
fn cache_opt_out(h: &HeaderMap, body: &Value) -> bool {
    let off = header_str(h, "x-tokenfair-cache")
        .is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "off" | "no" | "0" | "false" | "bypass" | "refresh"));
    let no_cache = header_str(h, header::CACHE_CONTROL.as_str())
        .is_some_and(|v| v.to_ascii_lowercase().contains("no-cache") || v.to_ascii_lowercase().contains("no-store"));
    let many = body.get("n").and_then(Value::as_u64).is_some_and(|n| n > 1);
    off || no_cache || many
}

/// Which configured provider a personal key is for: the `X-Tokenfair-Provider`
/// header, else a provider named as the model, else the only one allowed.
fn own_key_provider(st: &AppState, h: &HeaderMap, model: &str) -> Option<Arc<Provider>> {
    let allowed = &st.cfg.byok.providers;
    let name = match header_str(h, "x-tokenfair-provider") {
        Some(n) => n.to_string(),
        None if allowed.iter().any(|n| n == model) => model.to_string(),
        None if allowed.len() == 1 => allowed[0].clone(),
        None => return None,
    };
    allowed.contains(&name).then(|| st.providers.get(&name).cloned()).flatten()
}

fn cache_hit_response(st: &AppState, caller: &Caller, hit: cache::Hit, stream: bool) -> Option<Response> {
    let mut r = if stream {
        let sse = cache::as_stream(&hit.body)?;
        let mut r = Response::new(Body::from(sse));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
        r
    } else {
        let mut r = Response::new(Body::from(hit.body));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        r
    };
    let h = r.headers_mut();
    h.insert("x-tokenfair-cache", HeaderValue::from_static("hit"));
    if let Ok(v) = HeaderValue::from_str(&hit.provider) {
        h.insert("x-tokenfair-provider", v);
    }
    remaining_headers(&mut r, st, caller);
    Some(r)
}

/// Send the request with the user's own provider key. Nothing is counted against
/// the free shares, a refused key does not rest the provider for everyone else,
/// and the key itself is never logged or kept.
async fn own_key_answer(
    st: &AppState,
    caller: &Caller,
    p: &Provider,
    user_key: &str,
    mut body: Value,
    lang: Lang,
    stream: bool,
    started: Instant,
) -> Response {
    st.own_key_requests.fetch_add(1, Ordering::Relaxed);
    body["model"] = json!(p.model);
    let mut req = st
        .http
        .post(format!("{}/chat/completions", p.base_url))
        .header(header::CONTENT_TYPE, "application/json")
        .bearer_auth(user_key)
        .body(body.to_string());
    for (k, v) in &p.headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let wait = Duration::from_secs(st.cfg.server.request_timeout_secs);
    let resp = match tokio::time::timeout(wait, req.send()).await {
        Ok(Ok(r)) => r,
        _ => {
            log(caller, &p.name, 502, 0, started, "own-key");
            return error_response(StatusCode::BAD_GATEWAY, Msg::ByokFailed, lang, None);
        }
    };
    let status = resp.status();
    let code = status.as_u16();
    if !status.is_success() {
        log(caller, &p.name, code, 0, started, "own-key");
        return match code {
            401 | 403 => error_response(StatusCode::UNAUTHORIZED, Msg::ByokRejected, lang, None),
            429 => {
                let retry = resp
                    .headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<i64>().ok())
                    .unwrap_or(60)
                    .clamp(1, 86_400);
                error_response(StatusCode::TOO_MANY_REQUESTS, Msg::ByokLimit, lang, Some(retry))
            }
            408 | 500..=599 => error_response(StatusCode::BAD_GATEWAY, Msg::ByokFailed, lang, None),
            _ => {
                let bytes = resp.bytes().await.unwrap_or_default();
                let mut r = Response::new(Body::from(bytes));
                *r.status_mut() = StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST);
                r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
                r
            }
        };
    }
    let mut r = if stream {
        let mut r = Response::new(Body::from_stream(resp.bytes_stream()));
        let hs = r.headers_mut();
        hs.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
        hs.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        hs.insert("x-accel-buffering", HeaderValue::from_static("no"));
        r
    } else {
        let bytes = match tokio::time::timeout(wait, resp.bytes()).await {
            Ok(Ok(b)) => b,
            _ => return error_response(StatusCode::BAD_GATEWAY, Msg::ByokFailed, lang, None),
        };
        let mut r = Response::new(Body::from(bytes));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        r
    };
    log(caller, &p.name, 200, 0, started, "own-key");
    if let Ok(v) = HeaderValue::from_str(&p.name) {
        r.headers_mut().insert("x-tokenfair-provider", v);
    }
    r.headers_mut().insert("x-tokenfair-own-key", HeaderValue::from_static("1"));
    r
}

pub async fn chat_completions(st: Arc<AppState>, h: HeaderMap, client_ip: String, raw: Bytes) -> Response {
    let started = Instant::now();
    let mut body: Value = match serde_json::from_slice(&raw) {
        Ok(v @ Value::Object(_)) => v,
        _ => {
            let lang = pick_lang(&st, &h, "");
            return error_response(StatusCode::BAD_REQUEST, Msg::BadRequest, lang, None);
        }
    };
    let (all_text, last_user) = message_text(&body);
    let lang = pick_lang(&st, &h, &last_user);
    if body.get("messages").and_then(Value::as_array).is_none_or(|m| m.is_empty()) {
        return error_response(StatusCode::BAD_REQUEST, Msg::BadRequest, lang, None);
    }

    let caller = match auth::identify(&st.keys, &st.jwt, &h, &client_ip).await {
        Ok(c) => c,
        Err(m) => {
            let status = match m {
                Msg::OriginNotAllowed => StatusCode::FORBIDDEN,
                _ => StatusCode::UNAUTHORIZED,
            };
            return error_response(status, m, lang, None);
        }
    };
    let key = caller.key.clone();
    let stream = body.get("stream").and_then(Value::as_bool).unwrap_or(false);
    let requested_model = body.get("model").and_then(Value::as_str).unwrap_or("auto").to_string();

    // A personal provider key: the user pays their own provider, not the app.
    let own_key = match header_str(&h, "x-tokenfair-provider-key") {
        None => None,
        Some(_) if !st.cfg.byok_on(&key) => {
            return error_response(StatusCode::FORBIDDEN, Msg::ByokOff, lang, None);
        }
        Some(k) => match own_key_provider(&st, &h, &requested_model) {
            Some(p) => Some((p, k)),
            None => return error_response(StatusCode::BAD_REQUEST, Msg::ByokProvider, lang, None),
        },
    };

    apply_style(&mut body, key.style(&st.cfg.style));
    // Keep answers inside the app's budget (not for personal keys: that budget is the user's).
    if let (Some(cap), None) = (key.max_output_tokens, &own_key) {
        for field in ["max_tokens", "max_completion_tokens"] {
            let cur = body.get(field).and_then(Value::as_u64);
            if field == "max_tokens" || cur.is_some() {
                body[field] = json!(cur.map_or(cap as u64, |c| c.min(cap as u64)));
            }
        }
    }

    // The same question was answered a moment ago: reuse it, free of charge.
    let cache_key = (own_key.is_none() && st.cfg.cache_on(&key) && !cache_opt_out(&h, &body))
        .then(|| st.cache.key(&key.name, &body));
    if let Some(ck) = cache_key
        && let Some(hit) = st.cache.get(ck, now()) {
        let provider = hit.provider.clone();
        if let Some(r) = cache_hit_response(&st, &caller, hit, stream) {
            log(&caller, &provider, 200, 0, started, "cache-hit");
            return r;
        }
    }

    let t = now();
    if own_key.is_none()
        && let Err(denied) = st.usage.reserve(&caller.scopes, t) {
        let (msg, wait) = match denied {
            Denied::Minute(_) => (Msg::RateLimit, 60 - t % 60),
            Denied::Daily(0) if key.kind.public() && !caller.signed_in => {
                (Msg::AnonQuota, secs_to_reset(t))
            }
            Denied::Daily(0) => (Msg::UserQuota, secs_to_reset(t)),
            Denied::Daily(_) => (Msg::AppQuota, secs_to_reset(t)),
        };
        log(&caller, "-", 429, 0, started, "");
        let mut r = match key.quota_reply {
            QuotaReply::Message => quota_as_reply(msg, lang, wait, stream),
            QuotaReply::Error => error_response(StatusCode::TOO_MANY_REQUESTS, msg, lang, Some(wait)),
        };
        remaining_headers(&mut r, &st, &caller);
        return r;
    }

    // The content filter reads the user's message before any provider does.
    if st.cfg.moderation_on(&key) {
        match moderation::check(&st, &last_user).await {
            Verdict::Allow => {}
            Verdict::Block => {
                st.blocked.fetch_add(1, Ordering::Relaxed);
                log(&caller, "-", 400, 0, started, "blocked");
                return match key.quota_reply {
                    QuotaReply::Message => {
                        let mut r = notice_as_reply("tokenfair-blocked", Msg::ContentBlocked, lang, None, stream);
                        r.headers_mut().insert("x-tokenfair-blocked", HeaderValue::from_static("1"));
                        r
                    }
                    QuotaReply::Error => error_response(StatusCode::BAD_REQUEST, Msg::ContentBlocked, lang, None),
                };
            }
            Verdict::Unavailable if st.cfg.moderation.on_unavailable == OnUnavailable::Block => {
                if own_key.is_none() {
                    st.usage.release(&caller.scopes);
                }
                log(&caller, "-", 503, 0, started, "filter-unavailable");
                return error_response(StatusCode::SERVICE_UNAVAILABLE, Msg::ProvidersBusy, lang, Some(60));
            }
            Verdict::Unavailable => {}
        }
    }

    if let Some((p, user_key)) = own_key {
        return own_key_answer(&st, &caller, &p, user_key, body, lang, stream, started).await;
    }

    let arabic = i18n::is_mostly_arabic(&last_user);
    let prompt_tokens = estimate_tokens(all_text.chars().count());
    let ids: Vec<String> = caller.scopes.iter().map(|(id, _)| id.clone()).collect();

    for p in candidates(&st, &requested_model, arabic, key.route.as_deref()) {
        if !st.usage.provider_ready(&p.name, provider_limits(&p), now()) {
            continue;
        }
        body["model"] = json!(p.model);
        let payload = body.to_string();
        match try_provider(&st, &p, payload.as_bytes()).await {
            Attempt::Next => continue,
            Attempt::Reject(code, bytes) => {
                st.usage.release(&caller.scopes);
                log(&caller, &p.name, code.as_u16(), 0, started, "");
                let mut r = Response::new(Body::from(bytes));
                *r.status_mut() = code;
                r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
                return r;
            }
            Attempt::Done(resp) => {
                let mut out = if stream {
                    let mut meter = StreamMeter {
                        st: st.clone(),
                        ids,
                        provider: p.name.clone(),
                        prompt_tokens,
                        completion_chars: 0,
                        reported: None,
                        buf: Vec::new(),
                        cache: cache_key.map(|k| (k, p.model.clone())),
                        text: String::new(),
                        finished: false,
                        unfit: false,
                    };
                    st.usage.provider_ok(&p.name);
                    log(&caller, &p.name, 200, 0, started, "");
                    let s = resp.bytes_stream().map(move |chunk| {
                        if let Ok(b) = &chunk {
                            meter.feed(b);
                        }
                        chunk
                    });
                    let mut r = Response::new(Body::from_stream(s));
                    let hs = r.headers_mut();
                    hs.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
                    hs.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
                    hs.insert("x-accel-buffering", HeaderValue::from_static("no"));
                    r
                } else {
                    let wait = Duration::from_secs(st.cfg.server.request_timeout_secs);
                    let bytes = match tokio::time::timeout(wait, resp.bytes()).await {
                        Ok(Ok(b)) => b,
                        _ => {
                            st.usage.provider_failed(&p.name, "body cut off".into(), None, now());
                            continue;
                        }
                    };
                    let parsed: Option<Value> = serde_json::from_slice(&bytes).ok();
                    let tokens = parsed
                        .as_ref()
                        .and_then(|v| v.pointer("/usage/total_tokens").and_then(Value::as_u64))
                        .unwrap_or_else(|| {
                            let out_chars = parsed
                                .as_ref()
                                .and_then(|v| v.pointer("/choices/0/message/content").and_then(Value::as_str))
                                .map_or(0, |s| s.chars().count());
                            prompt_tokens + estimate_tokens(out_chars)
                        });
                    st.usage.provider_ok(&p.name);
                    st.usage.add_tokens(&ids, &p.name, tokens, now());
                    alerts::check_provider(&st, &p.name);
                    log(&caller, &p.name, 200, tokens, started, "");
                    if let Some(ck) = cache_key {
                        st.cache.put(ck, &p.name, bytes.clone(), now());
                    }
                    let mut r = Response::new(Body::from(bytes));
                    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
                    r
                };
                if let Ok(v) = HeaderValue::from_str(&p.name) {
                    out.headers_mut().insert("x-tokenfair-provider", v);
                }
                if cache_key.is_some() {
                    out.headers_mut().insert("x-tokenfair-cache", HeaderValue::from_static("miss"));
                }
                remaining_headers(&mut out, &st, &caller);
                return out;
            }
        }
    }

    // Nobody could answer: don't charge the user for it.
    st.usage.release(&caller.scopes);
    alerts::all_busy(&st);
    let soonest = st
        .providers
        .values()
        .filter(|p| p.enabled)
        .map(|p| st.usage.health(&p.name).cooldown_until - now())
        .filter(|w| *w > 0)
        .min()
        .unwrap_or(60)
        .clamp(5, 3600);
    log(&caller, "-", 503, 0, started, "");
    error_response(StatusCode::SERVICE_UNAVAILABLE, Msg::ProvidersBusy, lang, Some(soonest))
}

/// One line per request. Keys, messages and personal provider keys are never logged.
pub(crate) fn log(c: &Caller, provider: &str, status: u16, tokens: u64, started: Instant, note: &str) {
    let note = if note.is_empty() { String::new() } else { format!(" {note}") };
    eprintln!(
        "[tokenfair] key={} provider={provider} status={status} tokens={tokens} ms={}{note}",
        c.key.name,
        started.elapsed().as_millis()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_dates() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_797_206_400), "2026-12-14T00:00:00Z");
        assert_eq!(iso(951_782_400 + 3661), "2000-02-29T01:01:01Z");
    }

    #[test]
    fn token_estimate() {
        assert_eq!(estimate_tokens(0), 0);
        assert_eq!(estimate_tokens(9), 3);
    }
}

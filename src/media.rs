//! Speech to text (`/v1/audio/transcriptions`), text to speech (`/v1/audio/speech`)
//! and images (`/v1/images/generations`) through free providers, with the same keys,
//! daily shares, content filter and fallback as chat. Requests and answers follow
//! OpenAI's shapes, so OpenAI client libraries work unchanged.

use crate::auth;
use crate::config::{MediaApi, MediaKind, MediaProvider, OnUnavailable};
use crate::gateway::{self, error_response, log, remaining_headers, rest_after_error};
use crate::i18n::{self, Msg};
use crate::moderation::{self, Verdict};
use crate::usage::{Denied, Limits, now, secs_to_reset};
use crate::{AppState, alerts};
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// One field of a `multipart/form-data` body.
#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Bytes,
}

/// The boundary of a `multipart/form-data` content type.
pub fn boundary(content_type: &str) -> Option<String> {
    let mut items = content_type.split(';');
    if !items.next()?.trim().eq_ignore_ascii_case("multipart/form-data") {
        return None;
    }
    items
        .find_map(|p| {
            let (k, v) = p.split_once('=')?;
            k.trim().eq_ignore_ascii_case("boundary").then(|| v.trim().trim_matches('"').to_string())
        })
        .filter(|b| !b.is_empty() && b.len() <= 200 && !b.contains(['\r', '\n']))
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from > hay.len() || hay.len() - from < needle.len() {
        return None;
    }
    let last = hay.len() - needle.len();
    let mut i = from;
    while i <= last {
        i += hay[i..=last].iter().position(|b| *b == needle[0])?;
        if &hay[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Split a `multipart/form-data` body into its fields. `None` when it is malformed.
pub fn parse_multipart(body: &Bytes, boundary: &str) -> Option<Vec<Part>> {
    let first = format!("--{boundary}");
    let next = format!("\r\n--{boundary}");
    let mut pos = find(body, first.as_bytes(), 0)? + first.len();
    let mut parts = Vec::new();
    loop {
        match body.get(pos..pos + 2) {
            Some(b"--") => return Some(parts),
            Some(b"\r\n") => pos += 2,
            _ => return None,
        }
        let head_end = find(body, b"\r\n\r\n", pos)?;
        let head = std::str::from_utf8(&body[pos..head_end]).ok()?;
        let data_start = head_end + 4;
        let data_end = find(body, next.as_bytes(), data_start)?;
        let (mut name, mut filename, mut content_type) = (None, None, None);
        for line in head.split("\r\n") {
            let Some((k, v)) = line.split_once(':') else { continue };
            if k.trim().eq_ignore_ascii_case("content-disposition") {
                for item in v.split(';').skip(1) {
                    if let Some((a, b)) = item.split_once('=') {
                        let b = b.trim().trim_matches('"').to_string();
                        match a.trim() {
                            "name" => name = Some(b),
                            "filename" => filename = Some(b),
                            _ => {}
                        }
                    }
                }
            } else if k.trim().eq_ignore_ascii_case("content-type") {
                content_type = Some(v.trim().to_string());
            }
        }
        parts.push(Part { name: name?, filename, content_type, data: body.slice(data_start..data_end) });
        if parts.len() > 64 {
            return None;
        }
        pos = data_end + next.len();
    }
}

/// Write fields back as a `multipart/form-data` body.
pub fn build_multipart(parts: &[Part], boundary: &str) -> Vec<u8> {
    let clean = |s: &str| s.replace(['"', '\r', '\n'], "");
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"", clean(&p.name)).as_bytes());
        if let Some(f) = &p.filename {
            out.extend_from_slice(format!("; filename=\"{}\"", clean(f)).as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        if let Some(ct) = &p.content_type {
            out.extend_from_slice(format!("Content-Type: {}\r\n", ct.replace(['\r', '\n'], "")).as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&p.data);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    out
}

fn text_field(parts: &[Part], name: &str) -> Option<String> {
    let p = parts.iter().find(|p| p.name == name && p.filename.is_none())?;
    let s = std::str::from_utf8(&p.data).ok()?.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// What the app sent, read and checked.
enum Input {
    Audio { parts: Vec<Part>, boundary: String, format: String },
    Speech { body: Value, text: String },
    Image { body: Value, prompt: String },
}

impl Input {
    /// Text that the content filter reads and the language is guessed from.
    fn text(&self) -> &str {
        match self {
            Input::Audio { .. } => "",
            Input::Speech { text, .. } => text,
            Input::Image { prompt, .. } => prompt,
        }
    }

    fn model(&self) -> String {
        match self {
            Input::Audio { parts, .. } => text_field(parts, "model").unwrap_or_default(),
            Input::Speech { body, .. } | Input::Image { body, .. } => {
                body.get("model").and_then(Value::as_str).unwrap_or_default().to_string()
            }
        }
    }
}

fn parse(kind: MediaKind, h: &HeaderMap, raw: &Bytes) -> Option<Input> {
    match kind {
        MediaKind::Transcription => {
            let b = boundary(h.get(header::CONTENT_TYPE)?.to_str().ok()?)?;
            let parts = parse_multipart(raw, &b)?;
            if !parts.iter().any(|p| p.name == "file" && !p.data.is_empty()) {
                return None;
            }
            let format = text_field(&parts, "response_format").unwrap_or_else(|| "json".into());
            Some(Input::Audio { parts, boundary: b, format })
        }
        MediaKind::Speech | MediaKind::Image => {
            let body: Value = serde_json::from_slice(raw).ok().filter(Value::is_object)?;
            let field = if kind == MediaKind::Speech { "input" } else { "prompt" };
            let text = body.get(field)?.as_str()?.trim().to_string();
            if text.is_empty() {
                return None;
            }
            Some(if kind == MediaKind::Speech { Input::Speech { body, text } } else { Input::Image { body, prompt: text } })
        }
    }
}

/// Providers for this request, in order. The flag says that every speech provider
/// was skipped only because the text is longer than it can read.
fn candidates<'a>(st: &'a AppState, kind: MediaKind, model: &str, text: &str) -> (Vec<&'a MediaProvider>, bool) {
    let mut list: Vec<&MediaProvider> =
        st.cfg.media.providers.iter().filter(|p| p.enabled && p.kind == kind).collect();
    let mut too_long = false;
    if kind == MediaKind::Speech {
        let arabic = i18n::is_mostly_arabic(text);
        list.retain(|p| match p.lang.as_deref() {
            None => true,
            Some("ar") => arabic,
            Some(_) => !arabic,
        });
        // Arabic voices first for Arabic text; the sort keeps the config order otherwise.
        list.sort_by_key(|p| p.lang.as_deref() != Some("ar"));
        let chars = text.chars().count();
        let fits = |p: &&MediaProvider| p.max_input_chars.is_none_or(|m| chars <= m);
        too_long = !list.is_empty() && !list.iter().any(fits);
        list.retain(fits);
    }
    // An app may ask for one provider by name as the model; the others stay as fallback.
    if let Some(i) = list.iter().position(|p| p.name == model) {
        let p = list.remove(i);
        list.insert(0, p);
    }
    (list, too_long)
}

fn limits(p: &MediaProvider) -> Limits {
    Limits { requests: p.daily_requests, tokens: p.daily_tokens, rpm: p.rpm }
}

enum Got {
    Done(Response),
    /// The request itself was refused: pass the provider's answer through.
    Reject(StatusCode, Bytes),
    Next,
}

fn bytes_response(bytes: Bytes, content_type: &str) -> Response {
    let mut r = Response::new(Body::from(bytes));
    if let Ok(v) = HeaderValue::from_str(content_type) {
        r.headers_mut().insert(header::CONTENT_TYPE, v);
    }
    r
}

/// Turn a Cloudflare Workers AI answer into the OpenAI shape the app expects.
fn from_cloudflare(input: &Input, v: &Value) -> Option<Response> {
    let result = v.get("result")?;
    match input {
        Input::Audio { format, .. } => {
            let text = result.get("text")?.as_str()?.trim().to_string();
            Some(if format == "text" {
                bytes_response(Bytes::from(text), "text/plain; charset=utf-8")
            } else {
                gateway::json_response(StatusCode::OK, &json!({ "text": text }))
            })
        }
        Input::Image { body, .. } => {
            let img = result.get("image")?.as_str()?;
            let item = if body.get("response_format").and_then(Value::as_str) == Some("url") {
                json!({ "url": format!("data:image/jpeg;base64,{img}") })
            } else {
                json!({ "b64_json": img })
            };
            Some(gateway::json_response(StatusCode::OK, &json!({ "created": now(), "data": [item] })))
        }
        Input::Speech { .. } => None,
    }
}

async fn call(st: &AppState, p: &MediaProvider, input: &Input) -> Got {
    let counter = p.counter();
    let req = match (p.api, input) {
        (MediaApi::Openai, Input::Audio { parts, boundary, .. }) => {
            let mut parts: Vec<Part> = parts.iter().filter(|x| x.name != "model").cloned().collect();
            parts.push(Part { name: "model".into(), filename: None, content_type: None, data: Bytes::from(p.model.clone()) });
            st.http
                .post(format!("{}/audio/transcriptions", p.base_url))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
                .body(build_multipart(&parts, boundary))
        }
        (MediaApi::Openai, Input::Speech { body, .. }) => {
            let mut body = body.clone();
            body["model"] = json!(p.model);
            if let Some(v) = &p.voice {
                let asked = body.get("voice").and_then(Value::as_str).unwrap_or("");
                if !p.voices.iter().any(|x| x == asked) {
                    body["voice"] = json!(v);
                }
            }
            if let Some(f) = &p.response_format {
                body["response_format"] = json!(f);
            }
            st.http
                .post(format!("{}/audio/speech", p.base_url))
                .header(header::CONTENT_TYPE, "application/json")
                .body(body.to_string())
        }
        (MediaApi::Openai, Input::Image { body, .. }) => {
            let mut body = body.clone();
            body["model"] = json!(p.model);
            st.http
                .post(format!("{}/images/generations", p.base_url))
                .header(header::CONTENT_TYPE, "application/json")
                .body(body.to_string())
        }
        (MediaApi::Cloudflare, Input::Audio { parts, .. }) => {
            let Some(file) = parts.iter().find(|x| x.name == "file") else { return Got::Next };
            let url = format!("{}/run/{}", p.base_url, p.model);
            if p.model.contains("large-v3-turbo") {
                // This model takes the audio as base64 inside JSON.
                let mut body = json!({ "audio": B64.encode(&file.data) });
                if let Some(l) = text_field(parts, "language") {
                    body["language"] = json!(l);
                }
                if let Some(pr) = text_field(parts, "prompt") {
                    body["initial_prompt"] = json!(pr);
                }
                st.http.post(url).header(header::CONTENT_TYPE, "application/json").body(body.to_string())
            } else {
                st.http.post(url).header(header::CONTENT_TYPE, "application/octet-stream").body(file.data.clone())
            }
        }
        (MediaApi::Cloudflare, Input::Image { prompt, body }) => {
            let mut b = json!({ "prompt": prompt, "steps": p.steps.unwrap_or(4) });
            if let Some(seed) = body.get("seed").and_then(Value::as_u64) {
                b["seed"] = json!(seed);
            }
            st.http
                .post(format!("{}/run/{}", p.base_url, p.model))
                .header(header::CONTENT_TYPE, "application/json")
                .body(b.to_string())
        }
        // Refused when the config is loaded.
        (MediaApi::Cloudflare, Input::Speech { .. }) => return Got::Next,
    };
    let mut req = req;
    if let Some(k) = &p.api_key {
        req = req.bearer_auth(k);
    }
    for (k, v) in &p.headers {
        req = req.header(k.as_str(), v.as_str());
    }

    let t = now();
    st.usage.provider_reserve(&counter, t);
    let wait = Duration::from_secs(st.cfg.server.request_timeout_secs);
    let resp = match tokio::time::timeout(wait, req.send()).await {
        Err(_) => {
            st.usage.provider_failed(&counter, "timeout".into(), None, t);
            return Got::Next;
        }
        Ok(Err(e)) => {
            st.usage.provider_failed(&counter, format!("connection: {}", e.without_url()), None, t);
            return Got::Next;
        }
        Ok(Ok(r)) => r,
    };
    let code = resp.status().as_u16();
    if !resp.status().is_success() {
        if rest_after_error(st, &counter, code, resp.headers(), t) {
            return Got::Next;
        }
        st.usage.provider_ok(&counter);
        let bytes = resp.bytes().await.unwrap_or_default();
        return Got::Reject(StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST), bytes);
    }
    let content_type = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let bytes = match tokio::time::timeout(wait, resp.bytes()).await {
        Ok(Ok(b)) => b,
        _ => {
            st.usage.provider_failed(&counter, "answer cut off".into(), None, now());
            return Got::Next;
        }
    };
    let out = match p.api {
        MediaApi::Openai => Some(bytes_response(bytes, &content_type)),
        MediaApi::Cloudflare => serde_json::from_slice::<Value>(&bytes).ok().and_then(|v| from_cloudflare(input, &v)),
    };
    match out {
        Some(r) => Got::Done(r),
        None => {
            st.usage.provider_failed(&counter, "answer could not be read".into(), None, now());
            Got::Next
        }
    }
}

pub async fn handle(st: Arc<AppState>, kind: MediaKind, h: HeaderMap, client_ip: String, raw: Bytes) -> Response {
    let started = Instant::now();
    let Some(input) = parse(kind, &h, &raw) else {
        let lang = gateway::pick_lang(&st, &h, "");
        return error_response(StatusCode::BAD_REQUEST, Msg::BadRequest, lang, None);
    };
    let lang = gateway::pick_lang(&st, &h, input.text());
    let caller = match auth::identify(&st.keys, &st.jwt, &h, &client_ip).await {
        Ok(c) => c,
        Err(m) => {
            let status = if m == Msg::OriginNotAllowed { StatusCode::FORBIDDEN } else { StatusCode::UNAUTHORIZED };
            return error_response(status, m, lang, None);
        }
    };
    let key = caller.key.clone();
    let what = kind.as_str();
    if !st.cfg.media_on(&key) {
        log(&caller, "-", 403, 0, started, what);
        return error_response(StatusCode::FORBIDDEN, Msg::MediaOff, lang, None);
    }
    let (list, too_long) = candidates(&st, kind, &input.model(), input.text());
    if list.is_empty() {
        log(&caller, "-", 400, 0, started, what);
        return if too_long {
            error_response(StatusCode::BAD_REQUEST, Msg::MediaTooLong, lang, None)
        } else {
            // No provider of this kind is set up (or none speaks this language).
            error_response(StatusCode::FORBIDDEN, Msg::MediaOff, lang, None)
        };
    }

    let mut scopes = caller.scopes.clone();
    if let Some(n) = st.cfg.media.user_daily_requests {
        scopes.push((format!("{}#media", scopes[0].0), Limits { requests: Some(n), tokens: None, rpm: None }));
    }
    let t = now();
    if let Err(denied) = st.usage.reserve(&scopes, t) {
        let (msg, wait) = match denied {
            Denied::Minute(_) => (Msg::RateLimit, 60 - t % 60),
            Denied::Daily(1) => (Msg::AppQuota, secs_to_reset(t)),
            Denied::Daily(_) if key.kind.public() && !caller.signed_in => (Msg::AnonQuota, secs_to_reset(t)),
            Denied::Daily(_) => (Msg::UserQuota, secs_to_reset(t)),
        };
        log(&caller, "-", 429, 0, started, what);
        let mut r = error_response(StatusCode::TOO_MANY_REQUESTS, msg, lang, Some(wait));
        remaining_headers(&mut r, &st, &caller);
        return r;
    }

    if st.cfg.moderation_on(&key) && !input.text().is_empty() {
        match moderation::check(&st, input.text()).await {
            Verdict::Allow => {}
            Verdict::Block => {
                st.blocked.fetch_add(1, Ordering::Relaxed);
                log(&caller, "-", 400, 0, started, "blocked");
                return error_response(StatusCode::BAD_REQUEST, Msg::ContentBlocked, lang, None);
            }
            Verdict::Unavailable if st.cfg.moderation.on_unavailable == OnUnavailable::Block => {
                st.usage.release(&scopes);
                log(&caller, "-", 503, 0, started, "filter-unavailable");
                return error_response(StatusCode::SERVICE_UNAVAILABLE, Msg::ProvidersBusy, lang, Some(60));
            }
            Verdict::Unavailable => {}
        }
    }

    for p in &list {
        let counter = p.counter();
        if !st.usage.provider_ready(&counter, limits(p), now()) {
            continue;
        }
        match call(&st, p, &input).await {
            Got::Next => continue,
            Got::Reject(code, bytes) => {
                st.usage.release(&scopes);
                log(&caller, &p.name, code.as_u16(), 0, started, what);
                let mut r = Response::new(Body::from(bytes));
                *r.status_mut() = code;
                r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
                return r;
            }
            Got::Done(mut r) => {
                st.usage.provider_ok(&counter);
                // Speech is counted by characters, the stricter measure: Groq's
                // free speech limits are small (3,600 a day) and set per account.
                let tokens = if kind == MediaKind::Speech { input.text().chars().count() as u64 } else { 0 };
                if tokens > 0 {
                    st.usage.add_tokens(&[], &counter, tokens, now());
                }
                alerts::check(&st, &counter, &p.name, p.daily_requests, p.daily_tokens);
                log(&caller, &p.name, 200, tokens, started, what);
                if let Ok(v) = HeaderValue::from_str(&p.name) {
                    r.headers_mut().insert("x-tokenfair-provider", v);
                }
                remaining_headers(&mut r, &st, &caller);
                return r;
            }
        }
    }

    st.usage.release(&scopes);
    let soonest = list
        .iter()
        .map(|p| st.usage.health(&p.counter()).cooldown_until - now())
        .filter(|w| *w > 0)
        .min()
        .unwrap_or(60)
        .clamp(5, 3600);
    log(&caller, "-", 503, 0, started, what);
    error_response(StatusCode::SERVICE_UNAVAILABLE, Msg::ProvidersBusy, lang, Some(soonest))
}

/// Which kinds this server can serve right now, for `/api/status`.
pub fn kinds_on(st: &AppState) -> Vec<&'static str> {
    if !st.cfg.media.enabled && !st.cfg.keys.iter().any(|k| k.media == Some(true)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for kind in [MediaKind::Transcription, MediaKind::Speech, MediaKind::Image] {
        if st.cfg.media.providers.iter().any(|p| p.enabled && p.kind == kind) {
            out.push(kind.as_str());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_roundtrip() {
        let body = Bytes::from_static(
            b"--XyZ\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\nwhisper-1\r\n\
              --XyZ\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.mp3\"\r\nContent-Type: audio/mpeg\r\n\r\n\x00\x01--X\r\n\x02\r\n\
              --XyZ--\r\n",
        );
        assert_eq!(boundary("multipart/form-data; boundary=\"XyZ\"").as_deref(), Some("XyZ"));
        assert_eq!(boundary("application/json"), None);
        let parts = parse_multipart(&body, "XyZ").unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(text_field(&parts, "model").as_deref(), Some("whisper-1"));
        assert_eq!(parts[1].filename.as_deref(), Some("a.mp3"));
        assert_eq!(&parts[1].data[..], b"\x00\x01--X\r\n\x02");
        let again = parse_multipart(&Bytes::from(build_multipart(&parts, "XyZ")), "XyZ").unwrap();
        assert_eq!(again[1].data, parts[1].data);
        assert_eq!(again[1].content_type.as_deref(), Some("audio/mpeg"));
        assert!(parse_multipart(&Bytes::from_static(b"--XyZ\r\nbroken"), "XyZ").is_none());
    }
}

//! End-to-end tests for mobile keys, speech and images, and quota alerts by webhook.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokenfair::{AppState, config::Config, router};

#[derive(Default)]
struct Upstream {
    /// (path, body as text) of every call.
    calls: Mutex<Vec<(String, String)>>,
    hooks: Mutex<Vec<Value>>,
}

async fn openai(State(up): State<Arc<Upstream>>, Path((name, rest)): Path<(String, String)>, body: Bytes) -> Response {
    let text = String::from_utf8_lossy(&body).to_string();
    up.calls.lock().unwrap().push((format!("{name}/{rest}"), text.clone()));
    if name == "busy" {
        return (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "60")], "slow down").into_response();
    }
    match rest.as_str() {
        "chat/completions" => axum::Json(json!({
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "hi"}, "finish_reason": "stop"}],
            "usage": {"total_tokens": 5}
        }))
        .into_response(),
        "audio/transcriptions" => axum::Json(json!({ "text": format!("heard by {name}") })).into_response(),
        "audio/speech" => {
            let v: Value = serde_json::from_str(&text).unwrap();
            let voice = v["voice"].as_str().unwrap_or("none").to_string();
            ([("content-type", "audio/wav")], format!("WAV {name} {voice}")).into_response()
        }
        "images/generations" => axum::Json(json!({ "created": 1, "data": [{ "b64_json": format!("img-{name}") }] })).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn cloudflare(State(up): State<Arc<Upstream>>, Path(model): Path<String>, body: Bytes) -> Response {
    let text = String::from_utf8_lossy(&body).to_string();
    up.calls.lock().unwrap().push((format!("cf/{model}"), text.clone()));
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if v.get("audio").is_some() {
        axum::Json(json!({ "success": true, "result": { "text": " from cloudflare " } })).into_response()
    } else if v.get("prompt").is_some() {
        axum::Json(json!({ "success": true, "result": { "image": "QUJD" } })).into_response()
    } else {
        StatusCode::BAD_REQUEST.into_response()
    }
}

async fn hook(State(up): State<Arc<Upstream>>, body: Bytes) -> Response {
    up.hooks.lock().unwrap().push(serde_json::from_slice(&body).unwrap_or(Value::Null));
    StatusCode::NO_CONTENT.into_response()
}

async fn serve(app: Router) -> SocketAddr {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
    });
    addr
}

const SK: &str = "tf_sk_media_server_key_0001";
const MK: &str = "tf_mk_media_mobile_key_0001";

struct Env {
    base: String,
    up: Arc<Upstream>,
    http: reqwest::Client,
}

async fn start(rest: &str) -> Env {
    start_full(rest, "").await
}

async fn start_with_phone(phone: &str) -> Env {
    start_full("", phone).await
}

async fn start_full(rest: &str, phone: &str) -> Env {
    tokenfair::init_tls();
    let up = Arc::new(Upstream::default());
    let fake = serve(
        Router::new()
            .route("/oa/{name}/{*rest}", post(openai))
            .route("/cf/run/{*model}", post(cloudflare))
            .route("/hook", post(hook))
            .with_state(up.clone()),
    )
    .await;
    let raw = format!(
        r#"
        [server]
        admin_key = "admin-key-for-tests"
        state_file = ""
        request_timeout_secs = 5

        [[providers]]
        name = "chat"
        base_url = "FAKE/oa/chat"
        model = "m"
        api_key = "k"

        {rest}

        [[keys]]
        name = "server"
        key = "{SK}"
        kind = "server"
        user_daily_requests = 50

        [[keys]]
        name = "phone"
        key = "{MK}"
        kind = "mobile"
        anon_daily_requests = 2
        {phone}
        "#
    )
    .replace("FAKE", &format!("http://{fake}"));
    let cfg = Config::from_toml(&raw).expect("config");
    let gw = serve(router(AppState::new(cfg))).await;
    Env { base: format!("http://{gw}"), up, http: reqwest::Client::new() }
}

const MEDIA: &str = r#"
    [media]
    enabled = true

    [[media.providers]]
    name = "stt"
    kind = "transcription"
    base_url = "FAKE/oa/stt"
    api_key = "k"
    model = "whisper-large-v3-turbo"

    [[media.providers]]
    name = "busy"
    kind = "speech"
    base_url = "FAKE/oa/busy"
    api_key = "k"
    model = "tts"
    lang = "en"

    [[media.providers]]
    name = "en-voice"
    kind = "speech"
    base_url = "FAKE/oa/en-voice"
    api_key = "k"
    model = "orpheus-v1-english"
    lang = "en"
    voice = "troy"
    voices = ["troy", "hannah"]
    response_format = "wav"
    max_input_chars = 40

    [[media.providers]]
    name = "ar-voice"
    kind = "speech"
    base_url = "FAKE/oa/ar-voice"
    api_key = "k"
    model = "orpheus-arabic-saudi"
    lang = "ar"
    voice = "noura"
    max_input_chars = 40

    [[media.providers]]
    name = "pics"
    kind = "image"
    api = "cloudflare"
    base_url = "FAKE/cf"
    api_key = "k"
    model = "@cf/black-forest-labs/flux-1-schnell"
"#;

fn audio_form(boundary: &str) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\nwhisper-1\r\n").as_bytes());
    b.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.m4a\"\r\nContent-Type: audio/mp4\r\n\r\n")
            .as_bytes(),
    );
    b.extend_from_slice(&[0, 1, 2, 3, 13, 10, 45, 45, 255]);
    b.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    b
}

impl Env {
    async fn json(&self, path: &str, key: &str, body: Value, extra: &[(&str, &str)]) -> reqwest::Response {
        let mut r = self
            .http
            .post(format!("{}{path}", self.base))
            .header("authorization", format!("Bearer {key}"))
            .header("content-type", "application/json")
            .body(body.to_string());
        for (k, v) in extra {
            r = r.header(*k, *v);
        }
        r.send().await.unwrap()
    }

    async fn chat(&self, key: &str, extra: &[(&str, &str)]) -> reqwest::Response {
        self.json("/v1/chat/completions", key, json!({"messages": [{"role": "user", "content": "hello"}]}), extra).await
    }

    fn paths(&self) -> Vec<String> {
        self.up.calls.lock().unwrap().iter().map(|c| c.0.clone()).collect()
    }
}

async fn code(r: reqwest::Response) -> String {
    let v: Value = r.json().await.unwrap();
    v["error"]["code"].as_str().unwrap_or("").to_string()
}

// ---------- Mobile keys ----------

#[tokio::test]
async fn mobile_key_works_without_origin_and_counts_each_device() {
    let env = start("").await;
    let a = [("x-tokenfair-device", "device-a")];
    assert_eq!(env.chat(MK, &a).await.status(), 200);
    assert_eq!(env.chat(MK, &a).await.status(), 200);
    let r = env.chat(MK, &a).await;
    assert_eq!(r.status(), 429);
    assert_eq!(code(r).await, "visitor_daily_limit");
    // Another phone has its own share.
    assert_eq!(env.chat(MK, &[("x-tokenfair-device", "device-b")]).await.status(), 200);
}

#[tokio::test]
async fn mobile_key_is_refused_on_websites() {
    let env = start("").await;
    let r = env.chat(MK, &[("origin", "https://example.com")]).await;
    assert_eq!(r.status(), 403);
    assert!(!r.headers().contains_key("access-control-allow-origin"));
}

#[tokio::test]
async fn mobile_key_ignores_the_server_user_header() {
    let env = start("").await;
    // X-Tokenfair-User is for server keys; a phone could otherwise pick a new name each time.
    for i in 0..2 {
        let u = format!("user-{i}");
        assert_eq!(env.chat(MK, &[("x-tokenfair-user", &u)]).await.status(), 200);
    }
    assert_eq!(env.chat(MK, &[("x-tokenfair-user", "user-9")]).await.status(), 429);
}

#[tokio::test]
async fn mobile_key_can_require_login() {
    let env = start("").await;
    drop(env);
    let env = start_with_phone("require_login = true").await;
    let r = env.chat(MK, &[("x-tokenfair-device", "device-a")]).await;
    assert_eq!(r.status(), 401);
    assert_eq!(code(r).await, "login_required");
}

// ---------- Speech and images ----------

#[tokio::test]
async fn media_is_off_by_default() {
    let env = start("").await;
    let r = env.json("/v1/audio/speech", SK, json!({"input": "hello"}), &[]).await;
    assert_eq!(r.status(), 403);
    assert_eq!(code(r).await, "media_not_available");
    let s: Value = env.http.get(format!("{}/api/status", env.base)).send().await.unwrap().json().await.unwrap();
    assert_eq!(s["media"], json!([]));
}

#[tokio::test]
async fn transcription_passes_the_file_and_sets_the_model() {
    let env = start(MEDIA).await;
    let b = "XyZbOuNdArY";
    let r = env
        .http
        .post(format!("{}/v1/audio/transcriptions", env.base))
        .header("authorization", format!("Bearer {SK}"))
        .header("content-type", format!("multipart/form-data; boundary={b}"))
        .body(audio_form(b))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-tokenfair-provider"], "stt");
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["text"], "heard by stt");
    let calls = env.up.calls.lock().unwrap().clone();
    let (_, sent) = calls.iter().find(|c| c.0 == "stt/audio/transcriptions").unwrap();
    assert!(sent.contains("whisper-large-v3-turbo"));
    assert!(!sent.contains("whisper-1"));
}

#[tokio::test]
async fn speech_falls_back_and_uses_the_provider_voice() {
    let env = start(MEDIA).await;
    let r = env.json("/v1/audio/speech", SK, json!({"input": "Good morning", "voice": "alloy"}), &[]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["content-type"], "audio/wav");
    assert_eq!(r.text().await.unwrap(), "WAV en-voice troy");
    assert_eq!(env.paths(), vec!["busy/audio/speech", "en-voice/audio/speech"]);

    // A voice the provider offers is kept. The busy provider is resting now.
    let r = env.json("/v1/audio/speech", SK, json!({"input": "Hi", "voice": "hannah"}), &[]).await;
    assert_eq!(r.text().await.unwrap(), "WAV en-voice hannah");
}

#[tokio::test]
async fn arabic_text_goes_to_the_arabic_voice() {
    let env = start(MEDIA).await;
    let r = env.json("/v1/audio/speech", SK, json!({"input": "صباح الخير يا صديقي"}), &[]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.text().await.unwrap(), "WAV ar-voice noura");
}

#[tokio::test]
async fn long_text_gets_a_clear_message() {
    let env = start(MEDIA).await;
    // Pass the busy provider by naming the one we want: it is first, the other stays as fallback.
    let long = "This sentence is much longer than forty characters in total.";
    let r = env.json("/v1/audio/speech", SK, json!({"input": long, "model": "en-voice"}), &[]).await;
    // The busy provider has no length limit, answers 429, and then nothing else fits.
    assert_eq!(r.status(), 503);
    let env = start(&MEDIA.replace("name = \"busy\"\n    kind = \"speech\"", "name = \"busy\"\n    kind = \"speech\"\n    enabled = false")).await;
    let r = env.json("/v1/audio/speech", SK, json!({"input": long}), &[]).await;
    assert_eq!(r.status(), 400);
    assert_eq!(code(r).await, "text_too_long");
}

#[tokio::test]
async fn cloudflare_images_come_back_in_openai_shape() {
    let env = start(MEDIA).await;
    let r = env.json("/v1/images/generations", SK, json!({"prompt": "a red fox"}), &[]).await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["data"][0]["b64_json"], "QUJD");
    let calls = env.up.calls.lock().unwrap().clone();
    let (path, sent) = &calls[0];
    assert_eq!(path, "cf/@cf/black-forest-labs/flux-1-schnell");
    let sent: Value = serde_json::from_str(sent).unwrap();
    assert_eq!(sent["prompt"], "a red fox");
    assert_eq!(sent["steps"], 4);

    let r = env.json("/images/generations", SK, json!({"prompt": "a fox", "response_format": "url"}), &[]).await;
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["data"][0]["url"], "data:image/jpeg;base64,QUJD");
}

#[tokio::test]
async fn cloudflare_transcription_sends_base64_json() {
    let cfg = MEDIA.replace(
        "name = \"stt\"\n    kind = \"transcription\"\n    base_url = \"FAKE/oa/stt\"",
        "name = \"stt\"\n    kind = \"transcription\"\n    api = \"cloudflare\"\n    base_url = \"FAKE/cf\"",
    );
    let env = start(&cfg).await;
    let b = "bNdRy";
    let r = env
        .http
        .post(format!("{}/v1/audio/transcriptions", env.base))
        .header("authorization", format!("Bearer {SK}"))
        .header("content-type", format!("multipart/form-data; boundary={b}"))
        .body(audio_form(b))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["text"], "from cloudflare");
    let calls = env.up.calls.lock().unwrap().clone();
    let sent: Value = serde_json::from_str(&calls[0].1).unwrap();
    assert_eq!(sent["audio"], "AAECAw0KLS3/");
}

#[tokio::test]
async fn media_has_its_own_daily_share() {
    let env = start(&MEDIA.replace("enabled = true", "enabled = true\n    user_daily_requests = 1")).await;
    let u = [("x-tokenfair-user", "sam")];
    assert_eq!(env.json("/v1/images/generations", SK, json!({"prompt": "a"}), &u).await.status(), 200);
    let r = env.json("/v1/images/generations", SK, json!({"prompt": "b"}), &u).await;
    assert_eq!(r.status(), 429);
    assert_eq!(code(r).await, "user_daily_limit");
    // Chat still works for the same person.
    assert_eq!(env.chat(SK, &u).await.status(), 200);
}

#[tokio::test]
async fn a_key_can_turn_media_off() {
    let raw = "[[providers]]\nname = \"p\"\nbase_url = \"http://127.0.0.1:9\"\nmodel = \"m\"\n".to_string()
        + &MEDIA.replace("FAKE", "http://127.0.0.1:9")
        + r#"
        [[keys]]
        name = "quiet"
        key = "tf_sk_media_quiet_key_0001"
        kind = "server"
        media = false
        [[keys]]
        name = "loud"
        key = "tf_sk_media_loud_key_0001"
        kind = "server"
    "#;
    let cfg = Config::from_toml(&raw).unwrap();
    let k = cfg.keys.iter().find(|k| k.name == "quiet").unwrap();
    assert!(!cfg.media_on(k));
    let k = cfg.keys.iter().find(|k| k.name == "loud").unwrap();
    assert!(cfg.media_on(k));
}

#[tokio::test]
async fn bad_media_requests_are_refused() {
    let env = start(MEDIA).await;
    let r = env.json("/v1/audio/speech", SK, json!({"input": "   "}), &[]).await;
    assert_eq!(r.status(), 400);
    let r = env.json("/v1/images/generations", SK, json!({"text": "no prompt"}), &[]).await;
    assert_eq!(r.status(), 400);
    let r = env
        .http
        .post(format!("{}/v1/audio/transcriptions", env.base))
        .header("authorization", format!("Bearer {SK}"))
        .header("content-type", "application/json")
        .body("{}")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
    assert!(env.paths().is_empty());
}

#[test]
fn cloudflare_speech_is_refused_in_the_config() {
    let raw = r#"
        [[providers]]
        name = "p"
        base_url = "http://127.0.0.1:9"
        model = "m"
        [media]
        enabled = true
        [[media.providers]]
        name = "cf-tts"
        kind = "speech"
        api = "cloudflare"
        base_url = "http://127.0.0.1:9"
        api_key = "k"
        model = "@cf/myshell-ai/melotts"
    "#;
    let e = Config::from_toml(raw).unwrap_err();
    assert!(e.contains("not supported"), "{e}");
}

// ---------- Alerts ----------

#[tokio::test]
async fn webhook_gets_a_warning_before_the_quota_runs_out() {
    let env = start(
        &(MEDIA.replace(
            "name = \"pics\"\n    kind = \"image\"",
            "name = \"pics\"\n    kind = \"image\"\n    daily_requests = 2",
        ) + "\n[alerts]\nwebhook_url = \"FAKE/hook\"\nthreshold_percent = 50\n"),
    )
    .await;
    assert_eq!(env.json("/v1/images/generations", SK, json!({"prompt": "a"}), &[]).await.status(), 200);
    let mut got = Vec::new();
    for _ in 0..50 {
        got = env.up.hooks.lock().unwrap().clone();
        if !got.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0]["event"], "near_limit");
    assert_eq!(got[0]["provider"], "pics");
    assert_eq!(got[0]["used"], 1);
    assert_eq!(got[0]["daily_limit"], 2);
    assert!(got[0]["text"].as_str().unwrap().contains("pics"));
    // Only one warning a day per provider.
    assert_eq!(env.json("/v1/images/generations", SK, json!({"prompt": "b"}), &[]).await.status(), 200);
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert_eq!(env.up.hooks.lock().unwrap().len(), 1);

    // The admin test button reaches the webhook too.
    let r = env
        .http
        .post(format!("{}/admin/api/test-alert", env.base))
        .header("authorization", "Bearer admin-key-for-tests")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["channels"][0]["channel"], "webhook");
    assert_eq!(v["channels"][0]["ok"], true);
    assert_eq!(env.up.hooks.lock().unwrap().last().unwrap()["event"], "test");

    let stats: Value = env
        .http
        .get(format!("{}/admin/api/stats", env.base))
        .header("authorization", "Bearer admin-key-for-tests")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["features"]["alerts"]["webhook"], true);
    assert_eq!(stats["features"]["media"]["enabled"], true);
    let pics = stats["features"]["media"]["providers"].as_array().unwrap().iter().find(|p| p["name"] == "pics").unwrap().clone();
    assert_eq!(pics["requests"], 2);
    assert!(stats["keys"].as_array().unwrap().iter().any(|k| k["kind"] == "mobile"));
}

#[tokio::test]
async fn test_alert_needs_the_admin_key_and_a_channel() {
    let env = start("").await;
    let url = format!("{}/admin/api/test-alert", env.base);
    let r = env.http.post(&url).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r = env.http.post(&url).header("authorization", "Bearer admin-key-for-tests").send().await.unwrap();
    assert_eq!(r.status(), 400);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["configured"], false);
}

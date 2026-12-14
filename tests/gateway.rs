//! End-to-end tests: a real Tokenfair server in front of fake providers.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use jsonwebtoken::{EncodingKey, Header, encode};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokenfair::{AppState, config::Config, router};

#[derive(Default)]
struct Upstream {
    calls: Mutex<Vec<(String, Value)>>,
}

async fn fake_provider(State(up): State<Arc<Upstream>>, Path(kind): Path<String>, h: HeaderMap, body: Bytes) -> Response {
    let v: Value = serde_json::from_slice(&body).unwrap();
    up.calls.lock().unwrap().push((kind.clone(), v.clone()));
    if kind == "auth" && h.get("authorization").and_then(|v| v.to_str().ok()) != Some("Bearer secret-provider-key") {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match kind.as_str() {
        "limited" => (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "120")], "slow down").into_response(),
        "broken" => (StatusCode::INTERNAL_SERVER_ERROR, "boom").into_response(),
        "badreq" => (StatusCode::BAD_REQUEST, axum::Json(json!({"error": {"message": "bad input"}}))).into_response(),
        _ => {
            let text = format!("hello from {kind}");
            if v["stream"].as_bool() == Some(true) {
                let mut sse = String::new();
                for piece in ["hel", "lo ", "from ", &kind] {
                    sse.push_str(&format!("data: {}\n\n", json!({"choices": [{"index": 0, "delta": {"content": piece}}]})));
                }
                sse.push_str("data: [DONE]\n\n");
                ([("content-type", "text/event-stream")], sse).into_response()
            } else {
                axum::Json(json!({
                    "id": "x", "object": "chat.completion", "model": v["model"],
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": text}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 32, "total_tokens": 42},
                    "echo": {"max_tokens": v["max_tokens"], "model": v["model"]}
                }))
                .into_response()
            }
        }
    }
}

async fn serve(app: Router) -> SocketAddr {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
    });
    addr
}

const JWT_SECRET: &str = "super-secret-jwt-token-with-at-least-32-characters";
const SK: &str = "tf_sk_test_server_key_0001";
const PK: &str = "tf_pk_test_browser_key_0001";
const MK: &str = "tf_sk_test_message_mode_01";

struct Env {
    base: String,
    up: Arc<Upstream>,
    http: reqwest::Client,
}

async fn start(providers: &str, routes: &str) -> Env {
    tokenfair::init_tls();
    let up = Arc::new(Upstream::default());
    let fake = serve(Router::new().route("/{kind}/chat/completions", post(fake_provider)).with_state(up.clone())).await;
    let raw = format!(
        r#"
        [server]
        admin_key = "admin-key-for-tests"
        state_file = ""
        request_timeout_secs = 5
        [auth]
        jwt_secret = "{JWT_SECRET}"
        {providers}
        {routes}
        [[keys]]
        name = "backend"
        key = "{SK}"
        kind = "server"
        user_daily_requests = 2
        max_output_tokens = 100
        [[keys]]
        name = "web"
        key = "{PK}"
        kind = "browser"
        allowed_origins = ["https://*.lovable.app", "http://localhost:*"]
        user_daily_requests = 5
        anon_daily_requests = 1
        [[keys]]
        name = "friendly"
        key = "{MK}"
        kind = "server"
        user_daily_requests = 1
        quota_reply = "message"
        "#
    )
    .replace("FAKE", &format!("http://{fake}"));
    let cfg = Config::from_toml(&raw).expect("config");
    let gw = serve(router(AppState::new(cfg))).await;
    Env { base: format!("http://{gw}"), up, http: reqwest::Client::new() }
}

fn providers(kinds: &[&str]) -> String {
    kinds
        .iter()
        .map(|k| format!("[[providers]]\nname = \"{k}\"\nbase_url = \"FAKE/{k}\"\nmodel = \"model-{k}\"\n"))
        .collect()
}

fn chat(text: &str) -> String {
    json!({"model": "auto", "messages": [{"role": "user", "content": text}]}).to_string()
}

impl Env {
    async fn post(&self, key: &str, body: String, extra: &[(&str, &str)]) -> reqwest::Response {
        let mut r = self
            .http
            .post(format!("{}/v1/chat/completions", self.base))
            .header("authorization", format!("Bearer {key}"))
            .header("content-type", "application/json")
            .body(body);
        for (k, v) in extra {
            r = r.header(*k, *v);
        }
        r.send().await.unwrap()
    }

    async fn stats(&self) -> Value {
        let r = self
            .http
            .get(format!("{}/admin/api/stats", self.base))
            .header("authorization", "Bearer admin-key-for-tests")
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        r.json().await.unwrap()
    }

    fn calls(&self) -> Vec<String> {
        self.up.calls.lock().unwrap().iter().map(|(k, _)| k.clone()).collect()
    }
}

fn user(sub: &str, role: &str) -> String {
    let exp = tokenfair::usage::now() + 3600;
    encode(
        &Header::default(),
        &json!({"sub": sub, "role": role, "aud": "authenticated", "exp": exp}),
        &EncodingKey::from_secret(JWT_SECRET.as_bytes()).unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn answers_and_counts_tokens() {
    let env = start(&providers(&["ok"]), "").await;
    let r = env.post(SK, chat("hi"), &[("x-tokenfair-user", "alice")]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-tokenfair-provider"], "ok");
    assert_eq!(r.headers()["x-tokenfair-requests-remaining"], "1");
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["choices"][0]["message"]["content"], "hello from ok");
    assert_eq!(v["echo"]["model"], "model-ok", "the provider's own model name is sent upstream");
    assert_eq!(v["echo"]["max_tokens"], 100, "max_output_tokens is applied");
    let s = env.stats().await;
    assert_eq!(s["providers"][0]["tokens"], 42);
    assert_eq!(s["top_users"][0]["user"], "u:alice");
}

#[tokio::test]
async fn falls_back_when_a_provider_is_out_of_quota() {
    let env = start(&providers(&["limited", "broken", "ok"]), "").await;
    let r = env.post(SK, chat("hi"), &[]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-tokenfair-provider"], "ok");
    assert_eq!(env.calls(), vec!["limited", "broken", "ok"]);
    // The 429 provider now rests for its Retry-After, so the next call skips it.
    let r = env.post(SK, chat("again"), &[("x-tokenfair-user", "bob")]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(env.calls(), vec!["limited", "broken", "ok", "broken", "ok"]);
    let s = env.stats().await;
    assert!(s["providers"][0]["cooldown_seconds"].as_i64().unwrap() > 100);
    assert_eq!(s["providers"][0]["available"], false);
}

#[tokio::test]
async fn daily_cap_per_user_with_translated_message() {
    let env = start(&providers(&["ok"]), "").await;
    for _ in 0..2 {
        assert_eq!(env.post(SK, chat("hi"), &[("x-tokenfair-user", "carol")]).await.status(), 200);
    }
    let r = env.post(SK, chat("hi"), &[("x-tokenfair-user", "carol"), ("accept-language", "ar-TN,ar;q=0.9")]).await;
    assert_eq!(r.status(), 429);
    assert!(r.headers().contains_key("retry-after"));
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "user_daily_limit");
    assert!(v["error"]["message"].as_str().unwrap().starts_with("انتهت حصتك اليومية"));
    // Another user still has a full share.
    assert_eq!(env.post(SK, chat("hi"), &[("x-tokenfair-user", "dave")]).await.status(), 200);
}

#[tokio::test]
async fn arabic_prompt_picks_arabic_language_without_header() {
    let env = start(&providers(&["ok"]), "").await;
    env.post(MK, chat("hi"), &[]).await;
    let r = env.post(MK, chat("مرحبا، اكتب لي قصة"), &[]).await;
    assert_eq!(r.status(), 200, "message mode answers with 200");
    assert_eq!(r.headers()["x-tokenfair-quota"], "exceeded");
    let v: Value = r.json().await.unwrap();
    assert!(v["choices"][0]["message"]["content"].as_str().unwrap().contains("حصتك"));
    assert_eq!(v["tokenfair"]["code"], "user_daily_limit");
}

#[tokio::test]
async fn quota_message_mode_also_streams() {
    let env = start(&providers(&["ok"]), "").await;
    env.post(MK, chat("hi"), &[]).await;
    let body = json!({"messages": [{"role": "user", "content": "hi"}], "stream": true}).to_string();
    let r = env.post(MK, body, &[]).await;
    assert_eq!(r.status(), 200);
    let text = r.text().await.unwrap();
    assert!(text.contains("today's AI allowance") && text.trim_end().ends_with("data: [DONE]"));
}

#[tokio::test]
async fn browser_key_only_works_on_allowed_origins() {
    let env = start(&providers(&["ok"]), "").await;
    let r = env.post(PK, chat("hi"), &[("origin", "https://evil.example")]).await;
    assert_eq!(r.status(), 403);
    assert!(!r.headers().contains_key("access-control-allow-origin"));
    let r = env.post(PK, chat("hi"), &[]).await;
    assert_eq!(r.status(), 403, "no Origin header at all");

    let r = env.post(PK, chat("hi"), &[("origin", "https://my-app.lovable.app")]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["access-control-allow-origin"], "https://my-app.lovable.app");

    // Visitors who are not signed in get the smaller share (1 per day here).
    let r = env.post(PK, chat("hi"), &[("origin", "https://my-app.lovable.app")]).await;
    assert_eq!(r.status(), 429);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "visitor_daily_limit");
    assert_eq!(r_headers_ok(&env).await, true);
}

async fn r_headers_ok(env: &Env) -> bool {
    let r = env
        .http
        .request(reqwest::Method::OPTIONS, format!("{}/v1/chat/completions", env.base))
        .header("origin", "http://localhost:5173")
        .header("access-control-request-method", "POST")
        .send()
        .await
        .unwrap();
    r.status() == 204
        && r.headers()["access-control-allow-origin"] == "http://localhost:5173"
        && r.headers()["access-control-allow-headers"].to_str().unwrap().contains("x-user-token")
}

#[tokio::test]
async fn supabase_login_gives_each_user_their_own_share() {
    let env = start(&providers(&["ok"]), "").await;
    let origin = ("origin", "https://my-app.lovable.app");
    let alice = user("alice-uuid", "authenticated");
    for _ in 0..5 {
        assert_eq!(env.post(PK, chat("hi"), &[origin, ("x-user-token", &alice)]).await.status(), 200);
    }
    assert_eq!(env.post(PK, chat("hi"), &[origin, ("x-user-token", &alice)]).await.status(), 429);
    let bob = user("bob-uuid", "authenticated");
    assert_eq!(env.post(PK, chat("hi"), &[origin, ("x-user-token", &bob)]).await.status(), 200);

    // A forged or expired token, or Supabase's public anon key, is refused.
    let r = env.post(PK, chat("hi"), &[origin, ("x-user-token", &format!("{alice}x"))]).await;
    assert_eq!(r.status(), 401);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "session_invalid");
    let anon = user("", "anon");
    assert_eq!(env.post(PK, chat("hi"), &[origin, ("x-user-token", &anon)]).await.status(), 401);

    let s = env.stats().await;
    let alice_row = s["top_users"].as_array().unwrap().iter().find(|u| u["user"] == "sb:alice-uuid").unwrap();
    assert_eq!(alice_row["requests"], 5);
}

#[tokio::test]
async fn streaming_passes_through_and_is_counted() {
    let env = start(&providers(&["ok"]), "").await;
    let body = json!({"messages": [{"role": "user", "content": "hello there"}], "stream": true}).to_string();
    let r = env.post(SK, body, &[("x-tokenfair-user", "erin")]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["content-type"], "text/event-stream");
    let text = r.text().await.unwrap();
    assert!(text.contains("\"from \"") && text.contains("[DONE]"));
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let s = env.stats().await;
    // No usage reported by the provider, so it is estimated: 3 prompt + 4 answer tokens.
    assert_eq!(s["providers"][0]["tokens"], 7);
}

#[tokio::test]
async fn all_providers_down_gives_a_clear_message_and_no_charge() {
    let env = start(&providers(&["limited", "broken"]), "").await;
    let r = env.post(SK, chat("hi"), &[("x-tokenfair-user", "frank"), ("accept-language", "fr")]).await;
    assert_eq!(r.status(), 503);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "providers_busy");
    assert!(v["error"]["message"].as_str().unwrap().starts_with("Toutes les sources"));
    let s = env.stats().await;
    assert_eq!(s["top_users"][0]["requests"], 0, "the failed request is given back");
}

#[tokio::test]
async fn arabic_prompts_use_the_arabic_route() {
    let env = start(&providers(&["ok", "arabic"]), "[routes]\ndefault = [\"ok\"]\narabic = [\"arabic\", \"ok\"]").await;
    let r = env.post(SK, chat("ما هي عاصمة تونس؟"), &[]).await;
    assert_eq!(r.headers()["x-tokenfair-provider"], "arabic");
    let r = env.post(SK, chat("What is the capital of Tunisia?"), &[("x-tokenfair-user", "g")]).await;
    assert_eq!(r.headers()["x-tokenfair-provider"], "ok");
}

#[tokio::test]
async fn client_errors_pass_through_without_fallback() {
    let env = start(&providers(&["badreq", "ok"]), "").await;
    let r = env.post(SK, chat("hi"), &[]).await;
    assert_eq!(r.status(), 400);
    assert_eq!(env.calls(), vec!["badreq"]);
}

#[tokio::test]
async fn provider_key_is_sent_upstream_and_bad_keys_are_refused() {
    let p = "[[providers]]\nname = \"auth\"\nbase_url = \"FAKE/auth\"\nmodel = \"m\"\napi_key = \"secret-provider-key\"\n";
    let env = start(p, "").await;
    assert_eq!(env.post(SK, chat("hi"), &[]).await.status(), 200);
    let r = env.post("tf_sk_wrong_key_wrong_key", chat("hi"), &[]).await;
    assert_eq!(r.status(), 401);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "invalid_key");
}

#[tokio::test]
async fn pages_status_and_admin_lock() {
    let env = start(&providers(&["ok"]), "").await;
    for path in ["/", "/playground", "/admin", "/sdk.js", "/assets/style.css", "/assets/app.js", "/favicon.svg", "/healthz"] {
        let r = env.http.get(format!("{}{path}", env.base)).send().await.unwrap();
        assert_eq!(r.status(), 200, "{path}");
    }
    let s: Value = env.http.get(format!("{}/api/status", env.base)).send().await.unwrap().json().await.unwrap();
    assert_eq!(s["providers"][0]["available"], true);
    assert!(s["providers"][0].get("model").is_none(), "public status hides details");
    let r = env.http.get(format!("{}/admin/api/stats", env.base)).header("authorization", "Bearer nope").send().await.unwrap();
    assert_eq!(r.status(), 401);
    let m: Value = env.http.get(format!("{}/v1/models", env.base)).send().await.unwrap().json().await.unwrap();
    assert_eq!(m["data"][0]["id"], "auto");
}

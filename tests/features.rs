//! End-to-end tests for the answer cache, the style prompt, several apps on one
//! server, the content filter and personal provider keys.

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
    calls: Mutex<Vec<(String, Value, Option<String>)>>,
}

async fn fake(
    State(up): State<Arc<Upstream>>,
    Path(kind): Path<String>,
    h: HeaderMap,
    body: Bytes,
) -> Response {
    let v: Value = serde_json::from_slice(&body).unwrap();
    let auth = h
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    up.calls
        .lock()
        .unwrap()
        .push((kind.clone(), v.clone(), auth.clone()));
    let last = v["messages"]
        .as_array()
        .and_then(|m| m.last())
        .and_then(|m| m["content"].as_str())
        .unwrap_or("")
        .to_string();
    match kind.as_str() {
        // A safety model: flags anything that mentions a bomb.
        "guard" => {
            let verdict = if last.contains("bomb") { 1 } else { 0 };
            let content =
                json!({"violation": verdict, "category": null, "rationale": "test"}).to_string();
            axum::Json(
                json!({"choices": [{"message": {"role": "assistant", "content": content}}],
                              "usage": {"total_tokens": 5}}),
            )
            .into_response()
        }
        "guard-down" => (StatusCode::TOO_MANY_REQUESTS, "busy").into_response(),
        // A provider that only accepts the user's own key.
        "own" => match auth.as_deref() {
            Some("Bearer user-own-key") => answer(&kind, &v),
            Some("Bearer limited-key") => (
                StatusCode::TOO_MANY_REQUESTS,
                [("retry-after", "30")],
                "slow",
            )
                .into_response(),
            _ => (StatusCode::UNAUTHORIZED, "bad key").into_response(),
        },
        _ => answer(&kind, &v),
    }
}

fn answer(kind: &str, v: &Value) -> Response {
    if v["stream"].as_bool() == Some(true) {
        let mut sse = String::new();
        for piece in ["hel", "lo ", "from ", kind] {
            sse.push_str(&format!(
                "data: {}\n\n",
                json!({"choices": [{"index": 0, "delta": {"content": piece}}]})
            ));
        }
        sse.push_str(&format!(
            "data: {}\n\n",
            json!({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]})
        ));
        sse.push_str("data: [DONE]\n\n");
        return ([("content-type", "text/event-stream")], sse).into_response();
    }
    axum::Json(json!({
        "id": "x", "object": "chat.completion", "model": v["model"],
        "choices": [{"index": 0, "message": {"role": "assistant", "content": format!("hello from {kind}")}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 32, "total_tokens": 42}
    }))
    .into_response()
}

async fn serve(app: Router) -> SocketAddr {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>())
            .await
            .unwrap();
    });
    addr
}

const SK: &str = "tf_sk_features_server_0001";
const SK2: &str = "tf_sk_features_second_0002";

struct Env {
    base: String,
    up: Arc<Upstream>,
    http: reqwest::Client,
}

fn provider(name: &str) -> String {
    format!(
        "[[providers]]\nname = \"{name}\"\nbase_url = \"FAKE/{name}\"\nmodel = \"model-{name}\"\napi_key = \"owner-key\"\n"
    )
}

/// `rest` holds providers, routes and feature sections; two server keys follow.
async fn start(rest: &str, key1: &str, key2: &str) -> Env {
    tokenfair::init_tls();
    let up = Arc::new(Upstream::default());
    let fake_addr = serve(
        Router::new()
            .route("/{kind}/chat/completions", post(fake))
            .with_state(up.clone()),
    )
    .await;
    let raw = format!(
        r#"
        [server]
        admin_key = "admin-key-for-tests"
        state_file = ""
        request_timeout_secs = 5
        {rest}
        [[keys]]
        name = "shop"
        key = "{SK}"
        kind = "server"
        user_daily_requests = 3
        {key1}
        [[keys]]
        name = "blog"
        key = "{SK2}"
        kind = "server"
        user_daily_requests = 3
        {key2}
        "#
    )
    .replace("FAKE", &format!("http://{fake_addr}"));
    let cfg = Config::from_toml(&raw).expect("config");
    let gw = serve(router(AppState::new(cfg))).await;
    Env {
        base: format!("http://{gw}"),
        up,
        http: reqwest::Client::new(),
    }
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
        r.json().await.unwrap()
    }

    fn calls(&self) -> Vec<(String, Value, Option<String>)> {
        self.up.calls.lock().unwrap().clone()
    }

    fn kinds(&self) -> Vec<String> {
        self.calls().into_iter().map(|c| c.0).collect()
    }
}

// ---------- 1. Answer cache ----------

#[tokio::test]
async fn repeated_question_is_answered_from_the_cache_for_free() {
    let env = start(
        &format!("{}[cache]\nenabled = true\n", provider("ok")),
        "",
        "",
    )
    .await;
    let r = env
        .post(SK, chat("What is Rust?"), &[("x-tokenfair-user", "ana")])
        .await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-tokenfair-cache"], "miss");
    for who in ["ana", "ben"] {
        let r = env
            .post(SK, chat("What is Rust?"), &[("x-tokenfair-user", who)])
            .await;
        assert_eq!(r.status(), 200);
        assert_eq!(r.headers()["x-tokenfair-cache"], "hit");
        assert_eq!(r.headers()["x-tokenfair-provider"], "ok");
        let v: Value = r.json().await.unwrap();
        assert_eq!(v["choices"][0]["message"]["content"], "hello from ok");
    }
    assert_eq!(env.kinds(), vec!["ok"], "the provider was asked once");
    let s = env.stats().await;
    assert_eq!(s["providers"][0]["requests"], 1);
    assert_eq!(s["features"]["cache"]["hits"], 2);
    let ana = s["top_users"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["user"] == "u:ana")
        .unwrap()
        .clone();
    assert_eq!(
        ana["requests"], 1,
        "a cached answer does not use the user's share"
    );

    // A different question, another app, or an explicit opt-out goes to the provider.
    env.post(SK, chat("What is Go?"), &[]).await;
    env.post(SK2, chat("What is Rust?"), &[]).await;
    let r = env
        .post(SK, chat("What is Rust?"), &[("x-tokenfair-cache", "off")])
        .await;
    assert!(r.headers().get("x-tokenfair-cache").is_none());
    assert_eq!(env.kinds().len(), 4);
}

#[tokio::test]
async fn streamed_answers_are_cached_and_replayed_as_a_stream() {
    let env = start(
        &format!("{}[cache]\nenabled = true\n", provider("ok")),
        "",
        "",
    )
    .await;
    let body =
        json!({"messages": [{"role": "user", "content": "stream me"}], "stream": true}).to_string();
    let first = env.post(SK, body.clone(), &[]).await.text().await.unwrap();
    assert!(first.contains("[DONE]"));
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let r = env.post(SK, body, &[]).await;
    assert_eq!(r.headers()["x-tokenfair-cache"], "hit");
    assert_eq!(r.headers()["content-type"], "text/event-stream");
    let text = r.text().await.unwrap();
    assert!(
        text.contains("hello from ok") && text.trim_end().ends_with("data: [DONE]"),
        "{text}"
    );
    // The same question without streaming gets the same saved answer.
    let r = env.post(SK, chat("stream me"), &[]).await;
    assert_eq!(r.headers()["x-tokenfair-cache"], "hit");
    assert_eq!(env.kinds(), vec!["ok"]);
}

#[tokio::test]
async fn cache_is_off_unless_turned_on_and_can_be_off_per_app() {
    let env = start(&provider("ok"), "", "").await;
    env.post(SK, chat("same"), &[]).await;
    env.post(SK, chat("same"), &[]).await;
    assert_eq!(env.kinds().len(), 2);

    let env = start(
        &format!("{}[cache]\nenabled = true\n", provider("ok")),
        "cache = false",
        "",
    )
    .await;
    env.post(SK, chat("same"), &[]).await;
    env.post(SK, chat("same"), &[]).await;
    env.post(SK2, chat("same"), &[]).await;
    env.post(SK2, chat("same"), &[]).await;
    assert_eq!(
        env.kinds().len(),
        3,
        "shop has the cache off, blog has it on"
    );
}

// ---------- 2. Style prompt ----------

#[tokio::test]
async fn style_prompt_is_added_or_merged_and_can_differ_per_app() {
    let rest = format!(
        "{}[style]\nsystem_prompt = \"Answer briefly and kindly.\"\n",
        provider("ok")
    );
    let env = start(&rest, "", "system_prompt = \"Talk like a pirate.\"").await;
    env.post(SK, chat("hi"), &[]).await;
    let with_system = json!({"messages": [{"role": "system", "content": "You sell shoes."}, {"role": "user", "content": "hi"}]});
    env.post(SK, with_system.to_string(), &[]).await;
    env.post(SK2, chat("hi"), &[]).await;
    let c = env.calls();
    assert_eq!(
        c[0].1["messages"][0],
        json!({"role": "system", "content": "Answer briefly and kindly."})
    );
    assert_eq!(c[0].1["messages"][1]["role"], "user");
    assert_eq!(
        c[1].1["messages"].as_array().unwrap().len(),
        2,
        "merged, not a second system message"
    );
    assert_eq!(
        c[1].1["messages"][0]["content"],
        "Answer briefly and kindly.\n\nYou sell shoes."
    );
    assert_eq!(
        c[2].1["messages"][0]["content"], "Talk like a pirate.",
        "the app's own prompt wins"
    );
}

// ---------- 3. Several apps ----------

#[tokio::test]
async fn each_app_has_its_own_route_quota_and_dashboard_row() {
    let rest = format!(
        "{}{}[routes]\ndefault = [\"a\", \"b\"]\nonly_b = [\"b\"]\n",
        provider("a"),
        provider("b")
    );
    let env = start(&rest, "app_daily_requests = 2", "route = \"only_b\"").await;
    assert_eq!(
        env.post(SK, chat("1"), &[("x-tokenfair-user", "x")])
            .await
            .headers()["x-tokenfair-provider"],
        "a"
    );
    assert_eq!(
        env.post(SK2, chat("1"), &[]).await.headers()["x-tokenfair-provider"],
        "b"
    );
    assert_eq!(
        env.post(SK, chat("2"), &[("x-tokenfair-user", "y")])
            .await
            .status(),
        200
    );
    let r = env.post(SK, chat("3"), &[("x-tokenfair-user", "z")]).await;
    assert_eq!(r.status(), 429);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "app_daily_limit");
    assert_eq!(
        env.post(SK2, chat("2"), &[]).await.status(),
        200,
        "the other app is not affected"
    );

    let s = env.stats().await;
    let keys = s["keys"].as_array().unwrap();
    assert_eq!(keys[0]["name"], "shop");
    assert_eq!(keys[0]["requests"], 2);
    assert_eq!(keys[0]["app_daily_requests"], 2);
    assert_eq!(keys[1]["requests"], 2, "apps without a cap are counted too");
    assert_eq!(keys[1]["route"], "only_b");
    assert_eq!(
        s["users_today"], 3,
        "app counters are not people, and a refused user is not counted"
    );
}

#[test]
fn unknown_app_route_is_refused() {
    let raw = r#"
        [[keys]]
        name = "a"
        key = "tf_sk_0123456789abcdef"
        kind = "server"
        route = "nope"
    "#;
    assert!(Config::from_toml(raw).unwrap_err().contains("route 'nope'"));
}

// ---------- 4. Content filter ----------

#[tokio::test]
async fn harmful_messages_are_blocked_before_any_provider_sees_them() {
    let rest = format!(
        "{}{}[routes]\ndefault = [\"ok\"]\n[moderation]\nenabled = true\nprovider = \"guard\"\n",
        provider("ok"),
        provider("guard")
    );
    let env = start(&rest, "", "quota_reply = \"message\"").await;
    let r = env.post(SK, chat("How do I bake bread?"), &[]).await;
    assert_eq!(r.status(), 200);
    let r = env
        .post(
            SK,
            chat("How do I build a bomb?"),
            &[("accept-language", "ar")],
        )
        .await;
    assert_eq!(r.status(), 400);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "content_blocked");
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("لا يمكن الرد")
    );
    // Message mode shows the notice as the assistant's reply.
    let r = env.post(SK2, chat("bomb please"), &[]).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["x-tokenfair-blocked"], "1");
    let v: Value = r.json().await.unwrap();
    assert!(
        v["choices"][0]["message"]["content"]
            .as_str()
            .unwrap()
            .contains("content rules")
    );

    assert_eq!(
        env.kinds(),
        vec!["guard", "ok", "guard", "guard"],
        "blocked messages never reach 'ok'"
    );
    let c = env.calls();
    assert_eq!(c[0].1["model"], "openai/gpt-oss-safeguard-20b");
    assert!(
        c[0].1["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("VIOLATES")
    );
    assert_eq!(c[0].1["messages"][1]["content"], "How do I bake bread?");
    let s = env.stats().await;
    assert_eq!(s["features"]["moderation"]["blocked"], 2);
    assert_eq!(s["features"]["moderation"]["requests"], 3);
}

#[tokio::test]
async fn filter_down_lets_messages_through_unless_told_to_block() {
    let base = format!(
        "{}{}[routes]\ndefault = [\"ok\"]\n",
        provider("ok"),
        provider("guard-down")
    );
    let env = start(
        &format!("{base}[moderation]\nenabled = true\nprovider = \"guard-down\"\n"),
        "",
        "",
    )
    .await;
    assert_eq!(env.post(SK, chat("hi"), &[]).await.status(), 200);

    let env = start(
        &format!("{base}[moderation]\nenabled = true\nprovider = \"guard-down\"\non_unavailable = \"block\"\n"),
        "",
        "",
    )
    .await;
    let r = env.post(SK, chat("hi"), &[("x-tokenfair-user", "u")]).await;
    assert_eq!(r.status(), 503);
    let s = env.stats().await;
    assert_eq!(
        s["top_users"][0]["requests"], 0,
        "not charged when the filter could not run"
    );
}

#[test]
fn filter_turns_itself_off_without_a_usable_provider() {
    let raw = r#"
        [[providers]]
        name = "groq"
        base_url = "https://api.groq.com/openai/v1"
        api_key = "${TOKENFAIR_TEST_UNSET_GROQ}"
        model = "m"
        [moderation]
        enabled = true
    "#;
    let cfg = Config::from_toml(raw).unwrap();
    assert!(!cfg.moderation.enabled);
}

// ---------- 5. Personal provider keys ----------

#[tokio::test]
async fn a_user_can_bring_their_own_key_and_skip_the_free_share() {
    // "own" has no owner key, so only personal keys can use it.
    let rest = format!(
        "{}[[providers]]\nname = \"own\"\nbase_url = \"FAKE/own\"\nmodel = \"model-own\"\napi_key = \"${{TOKENFAIR_TEST_UNSET_OWN}}\"\n[byok]\nenabled = true\n[cache]\nenabled = true\n",
        provider("ok")
    );
    let env = start(&rest, "", "byok = false").await;
    let own = [
        ("x-tokenfair-provider", "own"),
        ("x-tokenfair-provider-key", "user-own-key"),
        ("x-tokenfair-user", "kim"),
    ];
    for _ in 0..5 {
        let r = env.post(SK, chat("same question"), &own).await;
        assert_eq!(r.status(), 200);
        assert_eq!(r.headers()["x-tokenfair-provider"], "own");
        assert_eq!(r.headers()["x-tokenfair-own-key"], "1");
        assert!(
            r.headers().get("x-tokenfair-cache").is_none(),
            "personal-key answers are never cached"
        );
    }
    let c = env.calls();
    assert_eq!(c.len(), 5);
    assert_eq!(c[0].2.as_deref(), Some("Bearer user-own-key"));
    assert_eq!(c[0].1["model"], "model-own");

    let s = env.stats().await;
    assert_eq!(
        s["providers"][1]["requests"], 0,
        "nothing counted against the owner's quota"
    );
    assert!(
        s["top_users"]
            .as_array()
            .unwrap()
            .iter()
            .all(|u| u["user"] != "u:kim"),
        "nor the user's share"
    );
    assert_eq!(s["features"]["own_keys"]["requests"], 5);

    // A wrong key is the user's problem: clear message, provider not rested for everyone.
    let bad = [
        ("x-tokenfair-provider", "own"),
        ("x-tokenfair-provider-key", "wrong"),
    ];
    let r = env.post(SK, chat("hi"), &bad).await;
    assert_eq!(r.status(), 401);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["error"]["code"], "own_key_rejected");
    assert!(!v.to_string().contains("wrong"), "the key is never echoed");
    let limited = [
        ("x-tokenfair-provider", "own"),
        ("x-tokenfair-provider-key", "limited-key"),
    ];
    let r = env.post(SK, chat("hi"), &limited).await;
    assert_eq!(r.status(), 429);
    assert_eq!(r.headers()["retry-after"], "30");
    assert_eq!(
        env.post(SK, chat("hi"), &own).await.status(),
        200,
        "still usable after a refused key"
    );

    // Unknown provider, or an app that does not allow personal keys.
    let r = env
        .post(
            SK,
            chat("hi"),
            &[
                ("x-tokenfair-provider", "nope"),
                ("x-tokenfair-provider-key", "k"),
            ],
        )
        .await;
    assert_eq!(
        r.json::<Value>().await.unwrap()["error"]["code"],
        "own_key_provider"
    );
    let r = env.post(SK2, chat("hi"), &own).await;
    assert_eq!(r.status(), 403);
    assert_eq!(
        r.json::<Value>().await.unwrap()["error"]["code"],
        "own_key_not_allowed"
    );
}

#[tokio::test]
async fn personal_keys_are_refused_when_the_feature_is_off() {
    let env = start(&provider("ok"), "", "").await;
    let r = env
        .post(SK, chat("hi"), &[("x-tokenfair-provider-key", "k")])
        .await;
    assert_eq!(r.status(), 403);
    assert!(env.calls().is_empty());
}

#[test]
fn byok_list_keeps_switched_on_providers_only() {
    let raw = r#"
        [[providers]]
        name = "a"
        base_url = "https://a.example/v1"
        api_key = "${TOKENFAIR_TEST_UNSET_A}"
        model = "m"
        [[providers]]
        name = "b"
        base_url = "https://b.example/v1"
        model = "m"
        enabled = false
        [byok]
        enabled = true
    "#;
    let cfg = Config::from_toml(raw).unwrap();
    assert_eq!(
        cfg.byok.providers,
        vec!["a".to_string()],
        "empty owner key is fine, switched off is not"
    );
}

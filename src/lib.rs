//! Tokenfair: a tiny, self-hosted LLM gateway that pools free model APIs
//! and gives every user of your app a fair daily share.

pub mod alerts;
pub mod auth;
pub mod cache;
pub mod config;
pub mod gateway;
pub mod i18n;
pub mod media;
pub mod moderation;
pub mod usage;
mod web;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use config::{Config, Key, KeyKind, Provider};
use serde_json::json;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct AppState {
    pub cfg: Config,
    pub keys: Vec<Arc<Key>>,
    pub providers: HashMap<String, Arc<Provider>>,
    pub usage: usage::Usage,
    pub jwt: auth::JwtVerifier,
    pub http: reqwest::Client,
    pub started: i64,
    pub cache: cache::Cache,
    /// Messages the content filter refused since the server started.
    pub blocked: AtomicU64,
    /// Requests answered with a user's own provider key since the server started.
    pub own_key_requests: AtomicU64,
    /// Every origin any browser key allows, for CORS preflight.
    browser_origins: Vec<String>,
}

/// Install the TLS crypto provider once (ring, small and fast).
#[allow(deprecated)] // ring is smaller than aws-lc; post-quantum key exchange is not needed here
pub fn init_tls() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

impl AppState {
    pub fn new(cfg: Config) -> Arc<Self> {
        init_tls();
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .user_agent(concat!("tokenfair/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("http client");
        let keys = cfg.keys.iter().cloned().map(Arc::new).collect();
        let providers = cfg.providers.iter().map(|p| (p.name.clone(), Arc::new(p.clone()))).collect();
        let browser_origins = cfg
            .keys
            .iter()
            .filter(|k| k.kind == KeyKind::Browser)
            .flat_map(|k| k.allowed_origins.clone())
            .collect();
        Arc::new(Self {
            jwt: auth::JwtVerifier::new(cfg.auth.clone(), http.clone()),
            usage: usage::Usage::default(),
            started: usage::now(),
            cache: cache::Cache::new(&cfg.cache),
            blocked: AtomicU64::new(0),
            own_key_requests: AtomicU64::new(0),
            cfg,
            keys,
            providers,
            http,
            browser_origins,
        })
    }

    fn cors_origin(&self, h: &HeaderMap) -> Option<String> {
        let o = h.get(header::ORIGIN)?.to_str().ok()?;
        auth::origin_allowed(o, &self.browser_origins).then(|| o.to_string())
    }

    fn client_ip(&self, h: &HeaderMap, peer: SocketAddr) -> String {
        if self.cfg.server.trust_proxy {
            // The proxy in front of us appends the real client address last.
            if let Some(ip) = h
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.rsplit(',').next())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return ip.to_string();
            }
        }
        peer.ip().to_string()
    }
}

pub fn router(st: Arc<AppState>) -> Router {
    let limit = st.cfg.server.max_body_bytes;
    let mut r = Router::new();
    for p in web::DOC_PATHS {
        r = r.route(p, get(web::doc));
    }
    r
        .route("/v1/chat/completions", post(chat).options(preflight))
        .route("/chat/completions", post(chat).options(preflight))
        .route("/v1/models", get(models).options(preflight))
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/status", get(status))
        .route("/admin/api/stats", get(admin_stats))
        .route("/admin/api/test-alert", post(test_alert))
        .route("/", get(web::home))
        .route("/playground", get(web::playground))
        .route("/admin", get(web::admin))
        .route("/sdk.js", get(web::sdk))
        .route("/assets/style.css", get(web::style))
        .route("/assets/app.js", get(web::app_js))
        .route("/assets/stage.js", get(web::stage_js))
        .route("/favicon.svg", get(web::favicon))
        .route("/assets/i18n/{file}", get(web::i18n))
        .layer(DefaultBodyLimit::max(limit))
        .merge(media_router(&st))
        .with_state(st)
}

/// Speech-to-text, text-to-speech and images. Audio uploads get their own size limit.
fn media_router(st: &AppState) -> Router<Arc<AppState>> {
    use config::MediaKind::*;
    let up = st.cfg.media.max_upload_bytes.max(st.cfg.server.max_body_bytes);
    let small = st.cfg.server.max_body_bytes;
    let mut r = Router::new();
    for prefix in ["/v1", ""] {
        r = r
            .route(
                &format!("{prefix}/audio/transcriptions"),
                post(|s, c, h, b| media(s, c, h, b, Transcription)).options(preflight).layer(DefaultBodyLimit::max(up)),
            )
            .route(
                &format!("{prefix}/audio/speech"),
                post(|s, c, h, b| media(s, c, h, b, Speech)).options(preflight).layer(DefaultBodyLimit::max(small)),
            )
            .route(
                &format!("{prefix}/images/generations"),
                post(|s, c, h, b| media(s, c, h, b, Image)).options(preflight).layer(DefaultBodyLimit::max(small)),
            );
    }
    r
}

async fn media(
    State(st): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    h: HeaderMap,
    body: Bytes,
    kind: config::MediaKind,
) -> Response {
    let ip = st.client_ip(&h, peer);
    let origin = st.cors_origin(&h);
    let mut r = media::handle(st, kind, h, ip, body).await;
    gateway::cors(&mut r, origin.as_deref());
    r
}

async fn chat(
    State(st): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    h: HeaderMap,
    body: Bytes,
) -> Response {
    let ip = st.client_ip(&h, peer);
    let origin = st.cors_origin(&h);
    let mut r = gateway::chat_completions(st, h, ip, body).await;
    gateway::cors(&mut r, origin.as_deref());
    r
}

async fn preflight(State(st): State<Arc<AppState>>, h: HeaderMap) -> Response {
    let mut r = StatusCode::NO_CONTENT.into_response();
    if let Some(o) = st.cors_origin(&h) {
        gateway::cors(&mut r, Some(&o));
        let hs = r.headers_mut();
        hs.insert(header::ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static("GET, POST, OPTIONS"));
        hs.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static(
                "authorization, content-type, cache-control, apikey, x-tokenfair-key, x-user-token, x-tokenfair-lang, x-tokenfair-cache, x-tokenfair-provider, x-tokenfair-provider-key, x-tokenfair-device, x-stainless-os, x-stainless-lang, x-stainless-arch, x-stainless-runtime, x-stainless-runtime-version, x-stainless-package-version, x-stainless-retry-count, x-stainless-timeout",
            ),
        );
        hs.insert(header::ACCESS_CONTROL_MAX_AGE, HeaderValue::from_static("600"));
    }
    r
}

async fn models(State(st): State<Arc<AppState>>, h: HeaderMap) -> Response {
    let mut data = vec![json!({ "id": "auto", "object": "model", "owned_by": "tokenfair" })];
    for r in st.cfg.routes.keys().filter(|r| *r != "default") {
        data.push(json!({ "id": r, "object": "model", "owned_by": "tokenfair-route" }));
    }
    for p in st.cfg.providers.iter().filter(|p| p.enabled) {
        data.push(json!({ "id": p.name, "object": "model", "owned_by": "tokenfair-provider", "upstream_model": p.model }));
    }
    let mut r = gateway::json_response(StatusCode::OK, &json!({ "object": "list", "data": data }));
    gateway::cors(&mut r, st.cors_origin(&h).as_deref());
    r
}

fn provider_view(st: &AppState, p: &Provider, full: bool) -> serde_json::Value {
    let t = usage::now();
    let c = st.usage.provider(&p.name);
    let hl = st.usage.health(&p.name);
    let lim = usage::Limits { requests: p.daily_requests, tokens: p.daily_tokens, rpm: p.rpm };
    let ready = p.enabled && st.usage.provider_ready(&p.name, lim, t);
    let mut v = json!({ "name": p.name, "enabled": p.enabled, "available": ready });
    if full {
        v["model"] = json!(p.model);
        v["requests"] = json!(c.requests);
        v["tokens"] = json!(c.tokens);
        v["daily_requests"] = json!(p.daily_requests);
        v["daily_tokens"] = json!(p.daily_tokens);
        v["cooldown_seconds"] = json!((hl.cooldown_until - t).max(0));
        v["last_error"] = json!(hl.last_error);
    }
    v
}

async fn status(State(st): State<Arc<AppState>>) -> Response {
    let providers: Vec<_> = st.cfg.providers.iter().map(|p| provider_view(&st, p, false)).collect();
    gateway::json_response(
        StatusCode::OK,
        &json!({
            "name": "tokenfair",
            "version": VERSION,
            "uptime_seconds": usage::now() - st.started,
            "providers": providers,
            "routes": st.cfg.routes.keys().collect::<Vec<_>>(),
            "login": st.jwt.enabled(),
            "media": media::kinds_on(&st),
        }),
    )
}

fn admin_ok(st: &AppState, h: &HeaderMap) -> Result<(), Response> {
    let ok = match (&st.cfg.server.admin_key, h.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok())) {
        (Some(k), Some(v)) => v.strip_prefix("Bearer ").is_some_and(|b| auth::same(k, b.trim())),
        _ => false,
    };
    if ok {
        return Ok(());
    }
    let msg = if st.cfg.server.admin_key.is_none() {
        "The admin API is off. Set server.admin_key to turn it on."
    } else {
        "Wrong admin key."
    };
    Err(gateway::json_response(StatusCode::UNAUTHORIZED, &json!({ "error": { "message": msg } })))
}

/// Send a test message to each alert channel (admin only).
async fn test_alert(State(st): State<Arc<AppState>>, h: HeaderMap) -> Response {
    if let Err(r) = admin_ok(&st, &h) {
        return r;
    }
    let results = alerts::test(&st).await;
    let channels: Vec<_> = results
        .iter()
        .map(|(name, r)| json!({ "channel": name, "ok": r.is_ok(), "error": r.as_ref().err() }))
        .collect();
    let code = if channels.is_empty() { StatusCode::BAD_REQUEST } else { StatusCode::OK };
    let mut r = gateway::json_response(code, &json!({ "configured": !channels.is_empty(), "channels": channels }));
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn admin_stats(State(st): State<Arc<AppState>>, h: HeaderMap) -> Response {
    if let Err(r) = admin_ok(&st, &h) {
        return r;
    }
    let t = usage::now();
    let (total_users, top) = st.usage.top_users(100);
    let users: Vec<_> = top
        .into_iter()
        .map(|(id, c)| {
            let (key, who) = id.split_once('|').unwrap_or(("", &id));
            json!({ "key": key, "user": who, "requests": c.requests, "tokens": c.tokens })
        })
        .collect();
    let keys: Vec<_> = st
        .cfg
        .keys
        .iter()
        .map(|k| {
            let today = st.usage.user(&format!("{}|app", k.name));
            json!({ "name": k.name, "kind": k.kind.as_str(),
                    "user_daily_requests": k.user_daily_requests, "user_daily_tokens": k.user_daily_tokens,
                    "anon_daily_requests": k.anon_daily_requests, "app_daily_requests": k.app_daily_requests,
                    "app_daily_tokens": k.app_daily_tokens, "allowed_origins": k.allowed_origins,
                    "requests": today.requests, "tokens": today.tokens,
                    "route": k.route.as_deref().unwrap_or("default"),
                    "style": k.style(&st.cfg.style).is_some(), "cache": st.cfg.cache_on(k),
                    "moderation": st.cfg.moderation_on(k), "own_keys": st.cfg.byok_on(k),
                    "media": st.cfg.media_on(k) })
        })
        .collect();
    let media_providers: Vec<_> = st
        .cfg
        .media
        .providers
        .iter()
        .map(|p| {
            let c = st.usage.provider(&p.counter());
            let hl = st.usage.health(&p.counter());
            json!({ "name": p.name, "kind": p.kind.as_str(), "model": p.model, "enabled": p.enabled,
                    "requests": c.requests, "daily_requests": p.daily_requests,
                    "cooldown_seconds": (hl.cooldown_until - t).max(0), "last_error": hl.last_error })
        })
        .collect();
    let m = &st.cfg.moderation;
    let mc = st.usage.provider(moderation::COUNTER);
    let mh = st.usage.health(moderation::COUNTER);
    let features = json!({
        "cache": { "enabled": st.cfg.cache.enabled, "entries": st.cache.len(), "ttl_secs": st.cfg.cache.ttl_secs,
                   "hits": st.cache.hits.load(Ordering::Relaxed), "saved": st.cache.stores.load(Ordering::Relaxed) },
        "style": { "enabled": st.cfg.style.system_prompt.is_some() },
        "moderation": { "enabled": m.enabled || st.cfg.keys.iter().any(|k| k.moderation == Some(true)),
                        "provider": m.provider, "model": m.model, "requests": mc.requests,
                        "daily_requests": m.daily_requests, "blocked": st.blocked.load(Ordering::Relaxed),
                        "cooldown_seconds": (mh.cooldown_until - t).max(0), "last_error": mh.last_error },
        "own_keys": { "enabled": st.cfg.byok.enabled || st.cfg.keys.iter().any(|k| k.byok == Some(true)),
                      "providers": st.cfg.byok.providers, "requests": st.own_key_requests.load(Ordering::Relaxed) },
        "media": { "enabled": st.cfg.media.enabled || st.cfg.keys.iter().any(|k| k.media == Some(true)),
                   "user_daily_requests": st.cfg.media.user_daily_requests, "providers": media_providers },
        "alerts": { "telegram": st.cfg.alerts.telegram_on(), "webhook": st.cfg.alerts.webhook_url.is_some(),
                    "threshold_percent": st.cfg.alerts.threshold_percent },
    });
    let mut r = gateway::json_response(
        StatusCode::OK,
        &json!({
            "version": VERSION,
            "day": gateway::iso(usage::day_of(t) * usage::DAY),
            "resets_in_seconds": usage::secs_to_reset(t),
            "uptime_seconds": t - st.started,
            "providers": st.cfg.providers.iter().map(|p| provider_view(&st, p, true)).collect::<Vec<_>>(),
            "routes": st.cfg.routes,
            "keys": keys,
            "features": features,
            "users_today": total_users,
            "top_users": users,
        }),
    );
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

//! The small web pages and the browser SDK, compiled into the binary.

use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};

fn page(body: &'static str, ctype: &'static str, cache: &'static str) -> Response {
    let mut r = body.into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if ctype.starts_with("text/html") {
        h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
        h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
        h.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
            ),
        );
    }
    r
}

const HTML: &str = "text/html; charset=utf-8";

pub async fn home() -> Response {
    page(include_str!("../static/index.html"), HTML, "no-cache")
}
pub async fn playground() -> Response {
    page(include_str!("../static/playground.html"), HTML, "no-cache")
}
pub async fn admin() -> Response {
    page(include_str!("../static/admin.html"), HTML, "no-store")
}
pub async fn style() -> Response {
    page(include_str!("../static/style.css"), "text/css; charset=utf-8", "public, max-age=3600")
}
pub async fn app_js() -> Response {
    page(include_str!("../static/app.js"), "text/javascript; charset=utf-8", "public, max-age=3600")
}
pub async fn stage_js() -> Response {
    page(include_str!("../static/stage.js"), "text/javascript; charset=utf-8", "public, max-age=3600")
}
pub async fn favicon() -> Response {
    page(include_str!("../static/favicon.svg"), "image/svg+xml", "public, max-age=86400")
}
pub async fn sdk() -> Response {
    let mut r = page(include_str!("../static/sdk.js"), "text/javascript; charset=utf-8", "public, max-age=300");
    r.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    r
}

/// Guide pages, built by `tools/site.py` into `static/pages/`.
pub async fn doc(uri: axum::http::Uri) -> Response {
    let body = match uri.path().trim_end_matches('/') {
        "/docs" => include_str!("../static/pages/docs.html"),
        "/lovable" => include_str!("../static/pages/lovable.html"),
        "/keys" => include_str!("../static/pages/keys.html"),
        "/keys/groq" => include_str!("../static/pages/keys-groq.html"),
        "/keys/gemini" => include_str!("../static/pages/keys-gemini.html"),
        "/keys/cloudflare" => include_str!("../static/pages/keys-cloudflare.html"),
        "/keys/openrouter" => include_str!("../static/pages/keys-openrouter.html"),
        "/keys/mistral" => include_str!("../static/pages/keys-mistral.html"),
        "/keys/ollama" => include_str!("../static/pages/keys-ollama.html"),
        "/providers" => include_str!("../static/pages/providers.html"),
        "/self-host" => include_str!("../static/pages/self-host.html"),
        "/faq" => include_str!("../static/pages/faq.html"),
        "/changelog" => include_str!("../static/pages/changelog.html"),
        "/status" => include_str!("../static/pages/status.html"),
        "/privacy" => include_str!("../static/pages/privacy.html"),
        "/about" => include_str!("../static/pages/about.html"),
        _ => return (axum::http::StatusCode::NOT_FOUND, "not found").into_response(),
    };
    page(body, HTML, "no-cache")
}

/// The paths `doc` answers, for the router.
pub const DOC_PATHS: &[&str] = &[
    "/docs", "/lovable", "/keys", "/keys/groq", "/keys/gemini", "/keys/cloudflare", "/keys/openrouter",
    "/keys/mistral", "/keys/ollama", "/providers", "/self-host", "/faq", "/changelog", "/status", "/privacy", "/about",
];

/// Site translations, one file per language, fetched only when chosen.
pub async fn i18n(axum::extract::Path(file): axum::extract::Path<String>) -> Response {
    let body = match file.as_str() {
        "en.json" => include_str!("../static/i18n/en.json"),
        "ar.json" => include_str!("../static/i18n/ar.json"),
        "fr.json" => include_str!("../static/i18n/fr.json"),
        "es.json" => include_str!("../static/i18n/es.json"),
        "it.json" => include_str!("../static/i18n/it.json"),
        "hi.json" => include_str!("../static/i18n/hi.json"),
        "tr.json" => include_str!("../static/i18n/tr.json"),
        "de.json" => include_str!("../static/i18n/de.json"),
        "pt.json" => include_str!("../static/i18n/pt.json"),
        "ru.json" => include_str!("../static/i18n/ru.json"),
        "zh.json" => include_str!("../static/i18n/zh.json"),
        "ja.json" => include_str!("../static/i18n/ja.json"),
        "ko.json" => include_str!("../static/i18n/ko.json"),
        "id.json" => include_str!("../static/i18n/id.json"),
        "vi.json" => include_str!("../static/i18n/vi.json"),
        "pl.json" => include_str!("../static/i18n/pl.json"),
        "nl.json" => include_str!("../static/i18n/nl.json"),
        "uk.json" => include_str!("../static/i18n/uk.json"),
        "fa.json" => include_str!("../static/i18n/fa.json"),
        "ur.json" => include_str!("../static/i18n/ur.json"),
        _ => return (axum::http::StatusCode::NOT_FOUND, "not found").into_response(),
    };
    page(body, "application/json; charset=utf-8", "public, max-age=3600")
}

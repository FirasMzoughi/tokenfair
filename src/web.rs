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

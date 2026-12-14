//! New Supabase projects sign sessions with ES256 keys published as JWKS.

use axum::Router;
use axum::routing::{get, post};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::json;
use std::net::SocketAddr;
use tokenfair::{AppState, config::Config, router};

// Throwaway P-256 key made for this test only.
const PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgoxziUiuStwc7X9H5
FByJkj5WbCgmvH1gKp01r9MMgUOhRANCAARgbdp+Nmv6Mw/X31oJYsMPrMMh//CO
Rxkq4toPusgfVgPq2M4TNohCrDX8qYsFH7f5930FC84hpvzBa3NUlxEj
-----END PRIVATE KEY-----";
const X: &str = "YG3afjZr-jMP199aCWLDD6zDIf_wjkcZKuLaD7rIH1Y";
const Y: &str = "A-rYzhM2iEKsNfypiwUft_n3fQULziGm_MFrc1SXESM";

async fn serve(app: Router) -> SocketAddr {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap() });
    addr
}

#[tokio::test]
async fn es256_session_from_supabase_jwks() {
    tokenfair::init_tls();
    let jwks = json!({"keys": [{"kty": "EC", "crv": "P-256", "x": X, "y": Y, "kid": "k1", "alg": "ES256", "use": "sig"}]});
    let fake = serve(
        Router::new()
            .route("/auth/v1/.well-known/jwks.json", get(move || async move { axum::Json(jwks) }))
            .route(
                "/llm/chat/completions",
                post(|| async { axum::Json(json!({"choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}}]})) }),
            ),
    )
    .await;
    let cfg = Config::from_toml(&format!(
        r#"
        [server]
        state_file = ""
        [auth]
        supabase_url = "http://{fake}/"
        [[providers]]
        name = "llm"
        base_url = "http://{fake}/llm"
        model = "m"
        [[keys]]
        name = "web"
        key = "tf_pk_test_browser_key_0001"
        kind = "browser"
        allowed_origins = ["https://app.example.com"]
        require_login = true
        "#
    ))
    .unwrap();
    let gw = serve(router(AppState::new(cfg))).await;
    let http = reqwest::Client::new();
    let call = |token: Option<String>| {
        let mut r = http
            .post(format!("http://{gw}/v1/chat/completions"))
            .header("authorization", "Bearer tf_pk_test_browser_key_0001")
            .header("origin", "https://app.example.com")
            .body(r#"{"messages":[{"role":"user","content":"hi"}]}"#);
        if let Some(t) = token {
            r = r.header("x-user-token", t);
        }
        r.send()
    };

    let mut header = Header::new(Algorithm::ES256);
    header.kid = Some("k1".into());
    let exp = tokenfair::usage::now() + 600;
    let key = EncodingKey::from_ec_pem(PRIVATE_PEM.as_bytes()).unwrap();
    let good = encode(&header, &json!({"sub": "user-1", "role": "authenticated", "aud": "authenticated", "exp": exp}), &key).unwrap();
    assert_eq!(call(Some(good)).await.unwrap().status(), 200);

    // require_login: a visitor without a session is asked to sign in.
    let r = call(None).await.unwrap();
    assert_eq!(r.status(), 401);
    assert!(r.text().await.unwrap().contains("login_required"));

    // Expired token.
    let old = encode(&header, &json!({"sub": "user-1", "role": "authenticated", "aud": "authenticated", "exp": 1000}), &key).unwrap();
    assert_eq!(call(Some(old)).await.unwrap().status(), 401);

    // Unknown key id.
    header.kid = Some("other".into());
    let unknown = encode(&header, &json!({"sub": "user-1", "role": "authenticated", "aud": "authenticated", "exp": exp}), &key).unwrap();
    assert_eq!(call(Some(unknown)).await.unwrap().status(), 401);
}

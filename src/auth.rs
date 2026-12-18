//! Who is calling: which app key, which end user, from which website.

use crate::config::{Auth, Key, KeyKind};
use crate::i18n::Msg;
use crate::usage::Limits;
use axum::http::HeaderMap;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// The resolved caller of one request.
#[derive(Debug, Clone)]
pub struct Caller {
    pub key: Arc<Key>,
    /// (counter id, limits) — the end user first, then the whole app.
    pub scopes: Vec<(String, Limits)>,
    pub signed_in: bool,
    /// Echo for CORS when the request came from an allowed browser origin.
    pub origin: Option<String>,
}

/// Constant-time comparison so keys cannot be guessed byte by byte from timing.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn header<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(name).and_then(|v| v.to_str().ok()).map(str::trim).filter(|s| !s.is_empty())
}

fn bearer(h: &HeaderMap) -> Option<&str> {
    let v = header(h, "authorization")?;
    let (scheme, rest) = v.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| rest.trim()).filter(|s| !s.is_empty())
}

fn looks_like_jwt(s: &str) -> bool {
    s.matches('.').count() == 2 && s.len() > 30
}

/// Does `origin` (e.g. `https://app.lovable.app`) match a pattern such as
/// `https://*.lovable.app`, `http://localhost:*` or an exact origin?
pub fn origin_allowed(origin: &str, patterns: &[String]) -> bool {
    let origin = origin.trim_end_matches('/').to_ascii_lowercase();
    let Some((scheme, rest)) = origin.split_once("://") else { return false };
    let (host, port) = match rest.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) => (h, Some(p)),
        _ => (rest, None),
    };
    patterns.iter().any(|pat| {
        let pat = pat.trim().trim_end_matches('/').to_ascii_lowercase();
        if pat == "*" {
            return true;
        }
        let Some((pscheme, prest)) = pat.split_once("://") else { return false };
        if pscheme != scheme {
            return false;
        }
        let (phost, pport) = match prest.rsplit_once(':') {
            Some((h, p)) if p == "*" || p.chars().all(|c| c.is_ascii_digit()) => (h, Some(p)),
            _ => (prest, None),
        };
        let port_ok = match (pport, port) {
            (Some("*"), _) => true,
            (a, b) => a == b,
        };
        let host_ok = match phost.strip_prefix("*.") {
            Some(base) => host.len() > base.len() + 1 && host.ends_with(&format!(".{base}")),
            None => phost == host,
        };
        port_ok && host_ok
    })
}

#[derive(Debug, Deserialize)]
struct Claims {
    sub: Option<String>,
    role: Option<String>,
}

/// Verifies Supabase access tokens: HS256 with the project's JWT secret,
/// or ES256/RS256 with keys from the project's JWKS endpoint (cached).
pub struct JwtVerifier {
    cfg: Auth,
    http: reqwest::Client,
    jwks: RwLock<(HashMap<String, (Algorithm, DecodingKey)>, i64)>,
}

impl JwtVerifier {
    pub fn new(cfg: Auth, http: reqwest::Client) -> Self {
        Self { cfg, http, jwks: RwLock::new((HashMap::new(), 0)) }
    }

    pub fn enabled(&self) -> bool {
        self.cfg.jwt_secret.is_some() || self.cfg.supabase_url.is_some()
    }

    /// Returns the user id (`sub`) of a valid, signed-in user token.
    pub async fn verify(&self, token: &str) -> Option<String> {
        let header = jsonwebtoken::decode_header(token).ok()?;
        let (alg, key) = match header.alg {
            Algorithm::HS256 => (Algorithm::HS256, DecodingKey::from_secret(self.cfg.jwt_secret.as_ref()?.as_bytes()).ok()?),
            Algorithm::ES256 | Algorithm::RS256 => self.jwk(header.kid.as_deref()?).await?,
            _ => return None,
        };
        if alg != header.alg {
            return None;
        }
        let mut v = Validation::new(alg);
        v.set_audience(&[&self.cfg.jwt_audience]);
        v.leeway = 30;
        let data = jsonwebtoken::decode::<Claims>(token, &key, &v).ok()?;
        // A Supabase anon key is also a JWT, but it is not a person.
        if data.claims.role.as_deref().is_some_and(|r| r != "authenticated") {
            return None;
        }
        data.claims.sub.filter(|s| !s.is_empty() && s.len() <= 128)
    }

    async fn jwk(&self, kid: &str) -> Option<(Algorithm, DecodingKey)> {
        if let Some(k) = self.jwks.read().await.0.get(kid) {
            return Some(k.clone());
        }
        let base = self.cfg.supabase_url.as_ref()?;
        let now = crate::usage::now();
        {
            // Refresh at most once a minute, so random kids cannot flood Supabase.
            let mut g = self.jwks.write().await;
            if now - g.1 < 60 {
                return g.0.get(kid).cloned();
            }
            g.1 = now;
        }
        let url = format!("{base}/auth/v1/.well-known/jwks.json");
        let resp = self.http.get(&url).send().await.ok()?;
        let set: JwkSet = serde_json::from_slice(&resp.bytes().await.ok()?).ok()?;
        let mut map = HashMap::new();
        for jwk in &set.keys {
            let Some(id) = jwk.common.key_id.clone() else { continue };
            let alg = match &jwk.algorithm {
                jsonwebtoken::jwk::AlgorithmParameters::EllipticCurve(_) => Algorithm::ES256,
                jsonwebtoken::jwk::AlgorithmParameters::RSA(_) => Algorithm::RS256,
                _ => continue,
            };
            if let Ok(k) = DecodingKey::from_jwk(jwk) {
                map.insert(id, (alg, k));
            }
        }
        let mut g = self.jwks.write().await;
        g.0 = map;
        g.0.get(kid).cloned()
    }
}

/// An install id from a phone app: letters, digits and `-_.:` only, at most 64 characters.
fn clean_device_id(raw: &str) -> Option<String> {
    let s = raw.trim();
    let ok = !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    ok.then(|| s.to_string())
}

fn clean_user_id(raw: &str) -> Option<String> {
    let s: String = raw.chars().filter(|c| !c.is_control()).take(128).collect();
    (!s.trim().is_empty()).then(|| s.trim().to_string())
}

/// Find the key, check the origin, and work out which counters apply.
pub async fn identify(
    keys: &[Arc<Key>],
    jwt: &JwtVerifier,
    h: &HeaderMap,
    client_ip: &str,
) -> Result<Caller, Msg> {
    // The app key can come as `Authorization: Bearer`, `X-Tokenfair-Key` or `apikey`.
    let explicit = header(h, "x-tokenfair-key").or_else(|| header(h, "apikey"));
    let presented = explicit.or_else(|| bearer(h)).ok_or(Msg::InvalidKey)?;
    let key = keys.iter().find(|k| same(&k.key, presented)).cloned().ok_or(Msg::InvalidKey)?;

    // The end user's Supabase session token.
    let user_token = header(h, "x-user-token")
        .or_else(|| if explicit.is_some() { bearer(h).filter(|b| looks_like_jwt(b)) } else { None });

    let origin = header(h, "origin").map(str::to_string);
    match key.kind {
        KeyKind::Browser => match &origin {
            Some(o) if origin_allowed(o, &key.allowed_origins) => {}
            _ => return Err(Msg::OriginNotAllowed),
        },
        // Phone apps send no Origin. A web page always does, so a mobile key copied
        // into a website is refused before it spends anything.
        KeyKind::Mobile if origin.is_some() => return Err(Msg::OriginNotAllowed),
        _ => {}
    }

    let mut user_id = None;
    if let Some(tok) = user_token {
        if !jwt.enabled() {
            // Without auth settings we cannot trust the token; treat as anonymous.
        } else {
            match jwt.verify(tok).await {
                Some(sub) => user_id = Some(format!("sb:{sub}")),
                None => return Err(Msg::SessionInvalid),
            }
        }
    }
    let signed_in = user_id.is_some();
    if user_id.is_none() && key.kind == KeyKind::Server {
        if let Some(u) = header(h, "x-tokenfair-user").and_then(clean_user_id) {
            user_id = Some(format!("u:{u}"));
        }
    }

    let user_limits = Limits { requests: key.user_daily_requests, tokens: key.user_daily_tokens, rpm: key.user_rpm };
    let (id, limits) = match (user_id, key.kind) {
        (Some(u), _) => (format!("{}|{}", key.name, u), user_limits),
        (None, KeyKind::Server) => (format!("{}|app-server", key.name), user_limits),
        (None, kind) => {
            if key.require_login {
                return Err(Msg::LoginRequired);
            }
            let anon = Limits {
                requests: key.anon_daily_requests.or(key.user_daily_requests),
                tokens: key.anon_daily_tokens.or(key.user_daily_tokens),
                rpm: key.user_rpm,
            };
            // Phones on one mobile network often share an IP address, so a phone app may
            // name the install instead. Anyone can change that id: keep anon shares small
            // and use require_login for real apps.
            let device = (kind == KeyKind::Mobile).then(|| header(h, "x-tokenfair-device").and_then(clean_device_id)).flatten();
            match device {
                Some(d) => (format!("{}|dev:{d}", key.name), anon),
                None => (format!("{}|ip:{client_ip}", key.name), anon),
            }
        }
    };
    // The whole app is always counted, so the dashboard can show each app's day;
    // it only limits anything when the key sets app_daily_requests / app_daily_tokens.
    let scopes = vec![
        (id, limits),
        (
            format!("{}|app", key.name),
            Limits { requests: key.app_daily_requests, tokens: key.app_daily_tokens, rpm: None },
        ),
    ];
    let cors = if key.kind == KeyKind::Browser { origin } else { None };
    Ok(Caller { key, scopes, signed_in, origin: cors })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn origin_patterns() {
        let pats = p(&["https://*.lovable.app", "http://localhost:*", "https://myapp.com"]);
        assert!(origin_allowed("https://abc.lovable.app", &pats));
        assert!(origin_allowed("https://x.y.lovable.app", &pats));
        assert!(!origin_allowed("https://lovable.app", &pats));
        assert!(!origin_allowed("https://evil-lovable.app", &pats));
        assert!(!origin_allowed("https://abc.lovable.app.evil.com", &pats));
        assert!(!origin_allowed("http://abc.lovable.app", &pats));
        assert!(origin_allowed("http://localhost:5173", &pats));
        assert!(origin_allowed("http://localhost", &pats));
        assert!(origin_allowed("https://MyApp.com/", &pats));
        assert!(!origin_allowed("https://myapp.com:8443", &pats));
        assert!(!origin_allowed("null", &pats));
    }

    #[test]
    fn constant_time_eq() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "abcd"));
    }
}

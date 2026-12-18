//! Configuration: one TOML file, with `${ENV_VAR}` placeholders for secrets.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub server: Server,
    #[serde(default)]
    pub auth: Auth,
    #[serde(default)]
    pub alerts: Alerts,
    #[serde(default)]
    pub providers: Vec<Provider>,
    /// Named, ordered lists of provider names. `default` is used when the
    /// client asks for `auto`; `arabic` (optional) is used for Arabic prompts.
    #[serde(default)]
    pub routes: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub keys: Vec<Key>,
    #[serde(default)]
    pub cache: Cache,
    #[serde(default)]
    pub style: Style,
    #[serde(default)]
    pub moderation: Moderation,
    #[serde(default)]
    pub byok: Byok,
    #[serde(default)]
    pub media: Media,
}

/// Speech to text, text to speech and images, through their own free providers.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Media {
    pub enabled: bool,
    /// Largest audio file accepted by `/v1/audio/transcriptions`.
    pub max_upload_bytes: usize,
    /// Speech and image requests each user may make a day, all kinds together.
    /// They also count in the user's normal daily share. Empty = no extra cap.
    pub user_daily_requests: Option<u64>,
    pub providers: Vec<MediaProvider>,
}

impl Default for Media {
    fn default() -> Self {
        Self { enabled: false, max_upload_bytes: 25 * 1024 * 1024, user_daily_requests: None, providers: Vec::new() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    /// Audio in, text out (`/v1/audio/transcriptions`).
    Transcription,
    /// Text in, audio out (`/v1/audio/speech`).
    Speech,
    /// Prompt in, picture out (`/v1/images/generations`).
    Image,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MediaKind::Transcription => "transcription",
            MediaKind::Speech => "speech",
            MediaKind::Image => "image",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MediaApi {
    /// OpenAI-shaped endpoints under `base_url` (Groq and most others).
    #[default]
    Openai,
    /// Cloudflare Workers AI: `POST {base_url}/run/{model}`.
    Cloudflare,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaProvider {
    pub name: String,
    pub kind: MediaKind,
    #[serde(default)]
    pub api: MediaApi,
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    pub model: String,
    #[serde(default)]
    pub daily_requests: Option<u64>,
    /// Speech: characters read aloud a day are counted as tokens (about 4 characters each).
    #[serde(default)]
    pub daily_tokens: Option<u64>,
    #[serde(default)]
    pub rpm: Option<u32>,
    /// Speech: longer texts skip this provider.
    #[serde(default)]
    pub max_input_chars: Option<usize>,
    /// Speech: the voice used when the app asks for none, or for one not in `voices`.
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub voices: Vec<String>,
    /// Speech: the only audio format this provider makes (e.g. "wav").
    #[serde(default)]
    pub response_format: Option<String>,
    /// Speech: "ar" = used only for text written mostly in Arabic; any other code =
    /// never used for Arabic text. Empty = any language.
    #[serde(default)]
    pub lang: Option<String>,
    /// Images on Cloudflare: diffusion steps (more is slower and costs more neurons).
    #[serde(default)]
    pub steps: Option<u32>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default = "yes")]
    pub enabled: bool,
}

impl MediaProvider {
    /// Name of its daily counter, kept apart from the chat providers'.
    pub fn counter(&self) -> String {
        format!("media:{}", self.name)
    }
}

/// Answers kept in memory, so the same question asked again costs no provider quota.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Cache {
    pub enabled: bool,
    /// How long a saved answer stays valid.
    pub ttl_secs: u64,
    pub max_entries: usize,
    /// Answers longer than this are not saved.
    pub max_answer_bytes: usize,
}

impl Default for Cache {
    fn default() -> Self {
        Self { enabled: false, ttl_secs: 3600, max_entries: 1000, max_answer_bytes: 32 * 1024 }
    }
}

/// One system prompt added to every request, so replies keep the same voice
/// whichever provider answers.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Style {
    pub system_prompt: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OnUnavailable {
    /// Answer anyway when the filter cannot run (out of quota, down).
    #[default]
    Allow,
    /// Refuse to answer when the filter cannot run.
    Block,
}

/// Check each user message with a safety model before it reaches a provider.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Moderation {
    pub enabled: bool,
    /// A provider from `[[providers]]`; its URL and API key are used.
    pub provider: String,
    pub model: String,
    /// Your own rules. Empty = the built-in policy.
    pub policy: Option<String>,
    pub daily_requests: Option<u64>,
    pub rpm: Option<u32>,
    pub on_unavailable: OnUnavailable,
    /// Only the last this-many characters of the message are checked.
    pub max_chars: usize,
}

impl Default for Moderation {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "groq".into(),
            model: "openai/gpt-oss-safeguard-20b".into(),
            policy: None,
            daily_requests: Some(100),
            rpm: Some(3),
            on_unavailable: OnUnavailable::Allow,
            max_chars: 4000,
        }
    }
}

/// Bring your own key: a user may send their own provider key and skip the free shares.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Byok {
    pub enabled: bool,
    /// Providers a personal key may be used with. Empty = every provider in the config
    /// that is not switched off with `enabled = false`.
    pub providers: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Server {
    pub listen: String,
    /// Bearer key for `/admin`. Leave empty to disable the admin API.
    pub admin_key: Option<String>,
    /// Trust the last `X-Forwarded-For` hop (set when behind Caddy/nginx).
    pub trust_proxy: bool,
    /// Where daily counters survive restarts. Empty = memory only.
    pub state_file: Option<String>,
    /// Seconds to wait for an upstream to start answering.
    pub request_timeout_secs: u64,
    pub max_body_bytes: usize,
    /// Fallback language for messages: en, ar or fr.
    pub default_lang: String,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            listen: "0.0.0.0:8080".into(),
            admin_key: None,
            trust_proxy: false,
            state_file: Some("data/usage.json".into()),
            request_timeout_secs: 60,
            max_body_bytes: 1024 * 1024,
            default_lang: "en".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Auth {
    /// e.g. https://abcd.supabase.co — enables JWKS (ES256/RS256) verification.
    pub supabase_url: Option<String>,
    /// Legacy Supabase JWT secret (HS256).
    pub jwt_secret: Option<String>,
    pub jwt_audience: String,
}

impl Default for Auth {
    fn default() -> Self {
        Self { supabase_url: None, jwt_secret: None, jwt_audience: "authenticated".into() }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Alerts {
    pub telegram_bot_token: Option<String>,
    pub telegram_chat_id: Option<String>,
    /// A Discord, Slack or ntfy webhook, or any URL that takes a JSON POST.
    pub webhook_url: Option<String>,
    /// Alert when a provider passes this share of its daily quota.
    pub threshold_percent: u8,
}

impl Default for Alerts {
    fn default() -> Self {
        Self { telegram_bot_token: None, telegram_chat_id: None, webhook_url: None, threshold_percent: 80 }
    }
}

impl Alerts {
    pub fn telegram_on(&self) -> bool {
        self.telegram_bot_token.is_some() && self.telegram_chat_id.is_some()
    }

    pub fn any_on(&self) -> bool {
        self.telegram_on() || self.webhook_url.is_some()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub name: String,
    /// OpenAI-compatible base URL, without the trailing `/chat/completions`.
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    pub model: String,
    #[serde(default)]
    pub daily_requests: Option<u64>,
    #[serde(default)]
    pub daily_tokens: Option<u64>,
    #[serde(default)]
    pub rpm: Option<u32>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default = "yes")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyKind {
    /// Secret key for your own backend. It may name the end user with `X-Tokenfair-User`.
    Server,
    /// Publishable key for the browser. Works only from `allowed_origins`.
    Browser,
    /// Key built into a phone or desktop app (Flutter, React Native, Swift, Kotlin).
    /// Such apps send no `Origin`, so none is required; requests from web pages are refused.
    Mobile,
}

impl KeyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            KeyKind::Server => "server",
            KeyKind::Browser => "browser",
            KeyKind::Mobile => "mobile",
        }
    }

    /// Keys that ship inside an app, so anyone can read them: no trusted user id.
    pub fn public(self) -> bool {
        matches!(self, KeyKind::Browser | KeyKind::Mobile)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum QuotaReply {
    /// HTTP 429 with a translated error message.
    #[default]
    Error,
    /// HTTP 200 with the translated message as the assistant's reply,
    /// so apps that just print the answer show it to the user.
    Message,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub name: String,
    pub key: String,
    pub kind: KeyKind,
    #[serde(default)]
    pub allowed_origins: Vec<String>,
    /// Browser and mobile keys: refuse people who are not signed in.
    #[serde(default)]
    pub require_login: bool,
    #[serde(default)]
    pub user_daily_requests: Option<u64>,
    #[serde(default)]
    pub user_daily_tokens: Option<u64>,
    #[serde(default)]
    pub user_rpm: Option<u32>,
    #[serde(default)]
    pub anon_daily_requests: Option<u64>,
    #[serde(default)]
    pub anon_daily_tokens: Option<u64>,
    /// Cap for the whole app behind this key.
    #[serde(default)]
    pub app_daily_requests: Option<u64>,
    #[serde(default)]
    pub app_daily_tokens: Option<u64>,
    /// Clamp `max_tokens` on every request.
    #[serde(default)]
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub quota_reply: QuotaReply,
    /// This app's own route for model "auto" (a name from `[routes]`).
    #[serde(default)]
    pub route: Option<String>,
    /// This app's own system prompt. Overrides `[style]`; "" turns it off for this app.
    #[serde(default)]
    pub system_prompt: Option<String>,
    /// Turn the answer cache off for this app (`false`). Default: follow `[cache]`.
    #[serde(default)]
    pub cache: Option<bool>,
    /// Turn the content filter on or off for this app. Default: follow `[moderation]`.
    #[serde(default)]
    pub moderation: Option<bool>,
    /// Allow or refuse personal provider keys for this app. Default: follow `[byok]`.
    #[serde(default)]
    pub byok: Option<bool>,
    /// Allow or refuse speech and images for this app. Default: follow `[media]`.
    #[serde(default)]
    pub media: Option<bool>,
}

impl Key {
    /// The system prompt for this app: its own, else the global one. Empty = none.
    pub fn style<'a>(&'a self, global: &'a Style) -> Option<&'a str> {
        self.system_prompt
            .as_deref()
            .or(global.system_prompt.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

fn yes() -> bool {
    true
}

/// Replace `${NAME}` with the value of the environment variable `NAME`,
/// escaped for a TOML basic string. Unset variables become empty.
pub fn expand_env(raw: &str, get: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    let val = get(name).unwrap_or_default();
                    for c in val.chars() {
                        match c {
                            '\\' => out.push_str("\\\\"),
                            '"' => out.push_str("\\\""),
                            '\n' | '\r' => {}
                            c => out.push(c),
                        }
                    }
                } else {
                    out.push_str(&rest[start..start + 2 + end + 1]);
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn blank(v: &Option<String>) -> bool {
    v.as_deref().map(str::trim).unwrap_or("").is_empty()
}

impl Config {
    pub fn cache_on(&self, k: &Key) -> bool {
        self.cache.enabled && k.cache != Some(false)
    }

    pub fn moderation_on(&self, k: &Key) -> bool {
        k.moderation.unwrap_or(self.moderation.enabled)
    }

    pub fn byok_on(&self, k: &Key) -> bool {
        k.byok.unwrap_or(self.byok.enabled)
    }

    pub fn media_on(&self, k: &Key) -> bool {
        k.media.unwrap_or(self.media.enabled)
    }

    pub fn from_toml(raw: &str) -> Result<Self, String> {
        let text = expand_env(raw, |k| std::env::var(k).ok());
        let mut cfg: Config = toml::from_str(&text).map_err(|e| format!("config: {e}"))?;
        cfg.normalize()?;
        Ok(cfg)
    }

    pub fn load(path: &str) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
        Self::from_toml(&raw)
    }

    /// Validate and fill defaults. Returns warnings through `eprintln`.
    pub fn normalize(&mut self) -> Result<(), String> {
        if blank(&self.server.admin_key) {
            self.server.admin_key = None;
        }
        if blank(&self.server.state_file) {
            self.server.state_file = None;
        }
        for v in [&mut self.auth.supabase_url, &mut self.auth.jwt_secret] {
            if blank(v) {
                *v = None;
            }
        }
        if let Some(u) = &mut self.auth.supabase_url {
            *u = u.trim_end_matches('/').to_string();
        }
        for v in [&mut self.alerts.telegram_bot_token, &mut self.alerts.telegram_chat_id, &mut self.alerts.webhook_url] {
            if blank(v) {
                *v = None;
            }
        }
        if let Some(u) = &self.alerts.webhook_url
            && !(u.starts_with("https://") || u.starts_with("http://")) {
            return Err("alerts.webhook_url must start with https:// or http://".into());
        }
        self.alerts.threshold_percent = self.alerts.threshold_percent.clamp(1, 100);

        // Providers the owner did not switch off; a personal key may use them even
        // when the owner's own key is empty.
        let switched_on: Vec<String> =
            self.providers.iter().filter(|p| p.enabled).map(|p| p.name.clone()).collect();
        let mut names = HashSet::new();
        for p in &mut self.providers {
            if !names.insert(p.name.clone()) {
                return Err(format!("provider '{}' is defined twice", p.name));
            }
            p.base_url = p.base_url.trim_end_matches('/').to_string();
            if !(p.base_url.starts_with("http://") || p.base_url.starts_with("https://")) {
                return Err(format!("provider '{}': base_url must start with http:// or https://", p.name));
            }
            // A key written as ${VAR} whose variable is unset: skip the provider.
            if p.api_key.is_some() && blank(&p.api_key) {
                if p.enabled {
                    eprintln!("[tokenfair] provider '{}' skipped: its API key is empty", p.name);
                }
                p.enabled = false;
            }
        }
        let enabled: Vec<String> =
            self.providers.iter().filter(|p| p.enabled).map(|p| p.name.clone()).collect();
        if enabled.is_empty() {
            eprintln!("[tokenfair] warning: no provider is enabled; set at least one API key");
        }
        for (route, list) in &mut self.routes {
            for n in list.iter() {
                if !names.contains(n) {
                    return Err(format!("route '{route}' names unknown provider '{n}'"));
                }
            }
            list.retain(|n| enabled.contains(n));
        }
        self.routes.entry("default".into()).or_insert_with(|| enabled.clone());

        let mut keys = HashSet::new();
        let mut key_names = HashSet::new();
        for k in &self.keys {
            if k.key.trim().len() < 16 {
                return Err(format!("key '{}' is too short (use at least 16 characters)", k.name));
            }
            if !keys.insert(k.key.clone()) || !key_names.insert(k.name.clone()) {
                return Err(format!("key '{}' is defined twice", k.name));
            }
            if k.kind == KeyKind::Browser && k.allowed_origins.is_empty() {
                return Err(format!("browser key '{}' needs allowed_origins", k.name));
            }
        }
        for k in &self.keys {
            if let Some(r) = &k.route
                && !self.routes.contains_key(r) {
                return Err(format!("key '{}': route '{r}' is not in [routes]", k.name));
            }
        }

        if self.cache.max_entries == 0 || self.cache.ttl_secs == 0 {
            self.cache.enabled = false;
        }
        if blank(&self.style.system_prompt) {
            self.style.system_prompt = None;
        }
        if blank(&self.moderation.policy) {
            self.moderation.policy = None;
        }
        self.moderation.max_chars = self.moderation.max_chars.max(200);
        let wants_moderation = self.moderation.enabled || self.keys.iter().any(|k| k.moderation == Some(true));
        if wants_moderation {
            let usable = self
                .providers
                .iter()
                .find(|p| p.name == self.moderation.provider)
                .is_some_and(|p| p.enabled);
            if !usable {
                eprintln!(
                    "[tokenfair] content filter off: provider '{}' is missing or has no API key",
                    self.moderation.provider
                );
                self.moderation.enabled = false;
                for k in &mut self.keys {
                    if k.moderation == Some(true) {
                        k.moderation = None;
                    }
                }
            }
        }
        for n in &self.byok.providers {
            if !names.contains(n) {
                return Err(format!("byok names unknown provider '{n}'"));
            }
        }
        if self.byok.providers.is_empty() {
            self.byok.providers = switched_on;
        } else {
            self.byok.providers.retain(|n| switched_on.contains(n));
        }

        let mut media_names = HashSet::new();
        for p in &mut self.media.providers {
            if !media_names.insert(p.name.clone()) {
                return Err(format!("media provider '{}' is defined twice", p.name));
            }
            p.base_url = p.base_url.trim_end_matches('/').to_string();
            if !(p.base_url.starts_with("http://") || p.base_url.starts_with("https://")) {
                return Err(format!("media provider '{}': base_url must start with http:// or https://", p.name));
            }
            if p.api_key.is_some() && blank(&p.api_key) {
                if p.enabled && self.media.enabled {
                    eprintln!("[tokenfair] media provider '{}' skipped: its API key is empty", p.name);
                }
                p.enabled = false;
            }
            for v in [&mut p.voice, &mut p.response_format, &mut p.lang] {
                if blank(v) {
                    *v = None;
                }
            }
            p.steps = p.steps.map(|s| s.clamp(1, 8));
            if p.api == MediaApi::Cloudflare && p.kind == MediaKind::Speech {
                return Err(format!(
                    "media provider '{}': text to speech through Cloudflare is not supported; use api = \"openai\"",
                    p.name
                ));
            }
        }
        self.media.max_upload_bytes = self.media.max_upload_bytes.max(1024);

        if self.keys.is_empty() {
            eprintln!("[tokenfair] warning: no [[keys]] configured; every request will be refused");
        }
        if !matches!(self.server.default_lang.as_str(), "en" | "ar" | "fr") {
            self.server.default_lang = "en".into();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_expansion_escapes_and_skips_bad_names() {
        let get = |k: &str| match k {
            "A" => Some("x\"y\\z".to_string()),
            _ => None,
        };
        assert_eq!(expand_env("k = \"${A}\"", get), "k = \"x\\\"y\\\\z\"");
        assert_eq!(expand_env("${MISSING}-${bad name}-${", get), "-${bad name}-${");
    }

    #[test]
    fn provider_with_empty_key_is_disabled_and_default_route_filled() {
        let raw = r#"
            [[providers]]
            name = "groq"
            base_url = "https://api.groq.com/openai/v1/"
            api_key = "${TOKENFAIR_TEST_UNSET_VAR}"
            model = "llama"
            [[providers]]
            name = "ollama"
            base_url = "http://ollama:11434/v1"
            model = "qwen"
            [[keys]]
            name = "web"
            key = "tf_pk_0123456789abcdef"
            kind = "browser"
            allowed_origins = ["https://*.lovable.app"]
        "#;
        let cfg = Config::from_toml(raw).unwrap();
        assert!(!cfg.providers[0].enabled);
        assert_eq!(cfg.providers[0].base_url, "https://api.groq.com/openai/v1");
        assert_eq!(cfg.routes["default"], vec!["ollama".to_string()]);
    }

    #[test]
    fn browser_key_needs_origins() {
        let raw = r#"
            [[keys]]
            name = "web"
            key = "tf_pk_0123456789abcdef"
            kind = "browser"
        "#;
        assert!(Config::from_toml(raw).unwrap_err().contains("allowed_origins"));
    }

    #[test]
    fn unknown_provider_in_route_is_an_error() {
        let raw = r#"
            [routes]
            default = ["nope"]
        "#;
        assert!(Config::from_toml(raw).is_err());
    }
}

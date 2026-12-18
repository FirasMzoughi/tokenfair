//! End-user messages in 20 languages.
//! The person using an app should never see a raw "429".
//!
//! English, Arabic and French are written here by hand. The other languages
//! come from the `gw.*` keys of the website's translation files in
//! `static/i18n/`, so one file per language holds every string.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ar,
    Fr,
    Es,
    It,
    Hi,
    Tr,
    De,
    Pt,
    Ru,
    Zh,
    Ja,
    Ko,
    Id,
    Vi,
    Pl,
    Nl,
    Uk,
    Fa,
    Ur,
}

const ALL: [(Lang, &str); 20] = [
    (Lang::En, "en"),
    (Lang::Ar, "ar"),
    (Lang::Fr, "fr"),
    (Lang::Es, "es"),
    (Lang::It, "it"),
    (Lang::Hi, "hi"),
    (Lang::Tr, "tr"),
    (Lang::De, "de"),
    (Lang::Pt, "pt"),
    (Lang::Ru, "ru"),
    (Lang::Zh, "zh"),
    (Lang::Ja, "ja"),
    (Lang::Ko, "ko"),
    (Lang::Id, "id"),
    (Lang::Vi, "vi"),
    (Lang::Pl, "pl"),
    (Lang::Nl, "nl"),
    (Lang::Uk, "uk"),
    (Lang::Fa, "fa"),
    (Lang::Ur, "ur"),
];

impl Lang {
    pub fn code(self) -> &'static str {
        ALL.iter().find(|(l, _)| *l == self).map(|(_, c)| *c).unwrap_or("en")
    }

    pub fn parse(code: &str) -> Option<Lang> {
        let primary = code.trim().split(['-', '_']).next()?.to_ascii_lowercase();
        let primary = if primary == "in" { "id".to_string() } else { primary };
        ALL.iter().find(|(_, c)| *c == primary).map(|(l, _)| *l)
    }

    /// Pick from an `Accept-Language` header, in the order the browser gives.
    pub fn from_accept_language(header: &str) -> Option<Lang> {
        header.split(',').filter_map(|part| Lang::parse(part.split(';').next()?)).next()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    UserQuota,
    AnonQuota,
    AppQuota,
    RateLimit,
    LoginRequired,
    SessionInvalid,
    OriginNotAllowed,
    InvalidKey,
    ProvidersBusy,
    BadRequest,
    ContentBlocked,
    ByokOff,
    ByokProvider,
    ByokRejected,
    ByokLimit,
    ByokFailed,
    MediaOff,
    MediaTooLong,
}

/// Every message, for tests and tools.
pub const ALL_MSGS: [Msg; 18] = [
    Msg::UserQuota, Msg::AnonQuota, Msg::AppQuota, Msg::RateLimit, Msg::LoginRequired, Msg::SessionInvalid,
    Msg::OriginNotAllowed, Msg::InvalidKey, Msg::ProvidersBusy, Msg::BadRequest, Msg::ContentBlocked,
    Msg::ByokOff, Msg::ByokProvider, Msg::ByokRejected, Msg::ByokLimit, Msg::ByokFailed,
    Msg::MediaOff, Msg::MediaTooLong,
];

impl Msg {
    pub fn code(self) -> &'static str {
        match self {
            Msg::UserQuota => "user_daily_limit",
            Msg::AnonQuota => "visitor_daily_limit",
            Msg::AppQuota => "app_daily_limit",
            Msg::RateLimit => "rate_limited",
            Msg::LoginRequired => "login_required",
            Msg::SessionInvalid => "session_invalid",
            Msg::OriginNotAllowed => "origin_not_allowed",
            Msg::InvalidKey => "invalid_key",
            Msg::ProvidersBusy => "providers_busy",
            Msg::BadRequest => "bad_request",
            Msg::ContentBlocked => "content_blocked",
            Msg::ByokOff => "own_key_not_allowed",
            Msg::ByokProvider => "own_key_provider",
            Msg::ByokRejected => "own_key_rejected",
            Msg::ByokLimit => "own_key_limit",
            Msg::ByokFailed => "own_key_provider_down",
            Msg::MediaOff => "media_not_available",
            Msg::MediaTooLong => "text_too_long",
        }
    }
}

fn key(msg: Msg) -> &'static str {
    match msg {
        Msg::UserQuota => "gw.user",
        Msg::AnonQuota => "gw.anon",
        Msg::AppQuota => "gw.app",
        Msg::RateLimit => "gw.rate",
        Msg::LoginRequired => "gw.login",
        Msg::SessionInvalid => "gw.session",
        Msg::OriginNotAllowed => "gw.origin",
        Msg::InvalidKey => "gw.key",
        Msg::ProvidersBusy => "gw.busy",
        Msg::BadRequest => "gw.bad",
        Msg::ContentBlocked => "gw.blocked",
        Msg::ByokOff => "gw.byok.off",
        Msg::ByokProvider => "gw.byok.provider",
        Msg::ByokRejected => "gw.byok.rejected",
        Msg::ByokLimit => "gw.byok.limit",
        Msg::ByokFailed => "gw.byok.failed",
        Msg::MediaOff => "gw.media.off",
        Msg::MediaTooLong => "gw.media.long",
    }
}

fn file(lang: Lang) -> &'static str {
    match lang {
        Lang::Es => include_str!("../static/i18n/es.json"),
        Lang::It => include_str!("../static/i18n/it.json"),
        Lang::Hi => include_str!("../static/i18n/hi.json"),
        Lang::Tr => include_str!("../static/i18n/tr.json"),
        Lang::De => include_str!("../static/i18n/de.json"),
        Lang::Pt => include_str!("../static/i18n/pt.json"),
        Lang::Ru => include_str!("../static/i18n/ru.json"),
        Lang::Zh => include_str!("../static/i18n/zh.json"),
        Lang::Ja => include_str!("../static/i18n/ja.json"),
        Lang::Ko => include_str!("../static/i18n/ko.json"),
        Lang::Id => include_str!("../static/i18n/id.json"),
        Lang::Vi => include_str!("../static/i18n/vi.json"),
        Lang::Pl => include_str!("../static/i18n/pl.json"),
        Lang::Nl => include_str!("../static/i18n/nl.json"),
        Lang::Uk => include_str!("../static/i18n/uk.json"),
        Lang::Fa => include_str!("../static/i18n/fa.json"),
        Lang::Ur => include_str!("../static/i18n/ur.json"),
        Lang::En | Lang::Ar | Lang::Fr => "{}",
    }
}

/// The gateway's strings for one language, read once from its translation file.
fn table(lang: Lang) -> &'static HashMap<String, String> {
    static TABLES: OnceLock<Vec<HashMap<String, String>>> = OnceLock::new();
    let all = TABLES.get_or_init(|| {
        ALL.iter()
            .map(|(l, _)| {
                let full: HashMap<String, serde_json::Value> = serde_json::from_str(file(*l)).unwrap_or_default();
                full.into_iter()
                    .filter(|(k, _)| k.starts_with("gw."))
                    .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                    .collect()
            })
            .collect()
    });
    &all[ALL.iter().position(|(l, _)| *l == lang).unwrap_or(0)]
}

/// One string from a translation file, or None so the caller falls back to English.
fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang).get(key).map(String::as_str).filter(|s| !s.trim().is_empty())
}

/// Text for the end user. `wait_secs` fills "in 3 hours and 20 minutes".
pub fn text(msg: Msg, lang: Lang, wait_secs: Option<i64>) -> String {
    if !matches!(lang, Lang::En | Lang::Ar | Lang::Fr) {
        if let Some(t) = lookup(lang, key(msg)) {
            return t.replace("{w}", &duration(wait_secs.unwrap_or(0).max(60), lang));
        }
        return text(msg, Lang::En, wait_secs);
    }
    let w = duration(wait_secs.unwrap_or(0).max(60), lang);
    match (lang, msg) {
        (Lang::En, Msg::UserQuota) => format!("You've used today's AI allowance. It renews in {w}."),
        (Lang::En, Msg::AnonQuota) => format!("Today's free AI allowance for visitors is used up. Sign in for more, or come back in {w}."),
        (Lang::En, Msg::AppQuota) => format!("This app has used its AI allowance for today. Please try again in {w}."),
        (Lang::En, Msg::RateLimit) => format!("Too many requests in a short time. Please wait {w} and try again."),
        (Lang::En, Msg::LoginRequired) => "Please sign in to use the AI assistant.".into(),
        (Lang::En, Msg::SessionInvalid) => "Your session has expired. Please sign in again.".into(),
        (Lang::En, Msg::OriginNotAllowed) => "This key only works on the website it was made for.".into(),
        (Lang::En, Msg::InvalidKey) => "This Tokenfair key is not valid.".into(),
        (Lang::En, Msg::ProvidersBusy) => format!("All free AI sources are busy right now. Please try again in {w}."),
        (Lang::En, Msg::BadRequest) => "The request could not be read.".into(),
        (Lang::En, Msg::ContentBlocked) => "This message can't be answered because it goes against this app's content rules.".into(),
        (Lang::En, Msg::ByokOff) => "This app does not accept personal provider keys.".into(),
        (Lang::En, Msg::ByokProvider) => "Say which provider your own key is for (X-Tokenfair-Provider), choosing one this app allows.".into(),
        (Lang::En, Msg::ByokRejected) => "The provider refused your own API key. Check that it is correct and still active.".into(),
        (Lang::En, Msg::ByokLimit) => format!("Your own API key has reached its provider's limit. Please try again in {w}."),
        (Lang::En, Msg::ByokFailed) => "The provider of your own key did not answer. Please try again in a moment.".into(),
        (Lang::En, Msg::MediaOff) => "Speech and images are not available in this app.".into(),
        (Lang::En, Msg::MediaTooLong) => "This text is too long to read aloud in one go. Please send a shorter part.".into(),

        (Lang::Ar, Msg::UserQuota) => format!("انتهت حصتك اليومية من الذكاء الاصطناعي. تتجدد بعد {w}."),
        (Lang::Ar, Msg::AnonQuota) => format!("انتهت الحصة المجانية للزوار اليوم. سجّل الدخول للحصول على المزيد، أو عد بعد {w}."),
        (Lang::Ar, Msg::AppQuota) => format!("استهلك هذا التطبيق حصته اليومية من الذكاء الاصطناعي. حاول مجددًا بعد {w}."),
        (Lang::Ar, Msg::RateLimit) => format!("طلبات كثيرة في وقت قصير. انتظر {w} ثم حاول مجددًا."),
        (Lang::Ar, Msg::LoginRequired) => "سجّل الدخول لاستعمال المساعد الذكي.".into(),
        (Lang::Ar, Msg::SessionInvalid) => "انتهت جلستك. سجّل الدخول من جديد.".into(),
        (Lang::Ar, Msg::OriginNotAllowed) => "هذا المفتاح لا يعمل إلا على الموقع الذي صُنع له.".into(),
        (Lang::Ar, Msg::InvalidKey) => "مفتاح Tokenfair هذا غير صالح.".into(),
        (Lang::Ar, Msg::ProvidersBusy) => format!("كل مصادر الذكاء الاصطناعي المجانية مشغولة الآن. حاول مجددًا بعد {w}."),
        (Lang::Ar, Msg::BadRequest) => "تعذّرت قراءة الطلب.".into(),
        (Lang::Ar, Msg::ContentBlocked) => "لا يمكن الرد على هذه الرسالة لأنها تخالف قواعد المحتوى في هذا التطبيق.".into(),
        (Lang::Ar, Msg::ByokOff) => "هذا التطبيق لا يقبل مفاتيح المزوّدين الشخصية.".into(),
        (Lang::Ar, Msg::ByokProvider) => "حدّد المزوّد الذي يتبعه مفتاحك (X-Tokenfair-Provider)، واختر واحدًا يسمح به هذا التطبيق.".into(),
        (Lang::Ar, Msg::ByokRejected) => "رفض المزوّد مفتاح API الخاص بك. تأكد أنه صحيح وما زال فعّالًا.".into(),
        (Lang::Ar, Msg::ByokLimit) => format!("بلغ مفتاح API الخاص بك حدّ مزوّده. حاول مجددًا بعد {w}."),
        (Lang::Ar, Msg::ByokFailed) => "لم يردّ مزوّد مفتاحك. حاول مجددًا بعد قليل.".into(),
        (Lang::Ar, Msg::MediaOff) => "الصوت والصور غير متاحين في هذا التطبيق.".into(),
        (Lang::Ar, Msg::MediaTooLong) => "هذا النص أطول من أن يُقرأ بصوت عالٍ دفعة واحدة. أرسل جزءًا أقصر.".into(),

        (Lang::Fr, Msg::UserQuota) => format!("Vous avez utilisé votre quota d'IA du jour. Il se renouvelle dans {w}."),
        (Lang::Fr, Msg::AnonQuota) => format!("Le quota gratuit des visiteurs est épuisé pour aujourd'hui. Connectez-vous pour en avoir plus, ou revenez dans {w}."),
        (Lang::Fr, Msg::AppQuota) => format!("Cette application a utilisé son quota d'IA du jour. Réessayez dans {w}."),
        (Lang::Fr, Msg::RateLimit) => format!("Trop de demandes en peu de temps. Attendez {w} puis réessayez."),
        (Lang::Fr, Msg::LoginRequired) => "Connectez-vous pour utiliser l'assistant IA.".into(),
        (Lang::Fr, Msg::SessionInvalid) => "Votre session a expiré. Reconnectez-vous.".into(),
        (Lang::Fr, Msg::OriginNotAllowed) => "Cette clé ne fonctionne que sur le site pour lequel elle a été créée.".into(),
        (Lang::Fr, Msg::InvalidKey) => "Cette clé Tokenfair n'est pas valide.".into(),
        (Lang::Fr, Msg::ProvidersBusy) => format!("Toutes les sources d'IA gratuites sont occupées. Réessayez dans {w}."),
        (Lang::Fr, Msg::BadRequest) => "La requête n'a pas pu être lue.".into(),
        (Lang::Fr, Msg::ContentBlocked) => "Ce message ne peut pas recevoir de réponse car il enfreint les règles de contenu de cette application.".into(),
        (Lang::Fr, Msg::ByokOff) => "Cette application n'accepte pas les clés personnelles de fournisseur.".into(),
        (Lang::Fr, Msg::ByokProvider) => "Indiquez le fournisseur de votre propre clé (X-Tokenfair-Provider), parmi ceux que cette application autorise.".into(),
        (Lang::Fr, Msg::ByokRejected) => "Le fournisseur a refusé votre propre clé API. Vérifiez qu'elle est correcte et toujours active.".into(),
        (Lang::Fr, Msg::ByokLimit) => format!("Votre propre clé API a atteint la limite de son fournisseur. Réessayez dans {w}."),
        (Lang::Fr, Msg::ByokFailed) => "Le fournisseur de votre clé n'a pas répondu. Réessayez dans un instant.".into(),
        (Lang::Fr, Msg::MediaOff) => "La voix et les images ne sont pas disponibles dans cette application.".into(),
        (Lang::Fr, Msg::MediaTooLong) => "Ce texte est trop long pour être lu à voix haute en une fois. Envoyez une partie plus courte.".into(),
        _ => unreachable!("other languages return above"),
    }
}

fn duration(secs: i64, lang: Lang) -> String {
    let total_min = (secs + 59) / 60;
    let (h, m) = (total_min / 60, total_min % 60);
    let parts: Vec<String> = [(h, true), (m, false)]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, hour)| unit(n, hour, lang))
        .collect();
    let joiner = match lang {
        Lang::En => " and ",
        Lang::Ar => " و",
        Lang::Fr => " et ",
        other => lookup(other, "gw.and").unwrap_or(" and "),
    };
    parts.join(joiner)
}

fn unit(n: i64, hour: bool, lang: Lang) -> String {
    match lang {
        Lang::En | Lang::Ar | Lang::Fr => {}
        other => {
            let (one, many) = if hour { ("gw.h1", "gw.hn") } else { ("gw.m1", "gw.mn") };
            if let (Some(a), Some(b)) = (lookup(other, one), lookup(other, many)) {
                return if n == 1 { a.to_string() } else { b.replace("{n}", &n.to_string()) };
            }
            return unit(n, hour, Lang::En);
        }
    }
    match lang {
        Lang::En => format!("{n} {}{}", if hour { "hour" } else { "minute" }, if n == 1 { "" } else { "s" }),
        Lang::Fr => format!("{n} {}{}", if hour { "heure" } else { "minute" }, if n == 1 { "" } else { "s" }),
        Lang::Ar => {
            let (one, two, few, many) = if hour {
                ("ساعة", "ساعتين", "ساعات", "ساعة")
            } else {
                ("دقيقة", "دقيقتين", "دقائق", "دقيقة")
            };
            match n {
                1 => one.to_string(),
                2 => two.to_string(),
                3..=10 => format!("{n} {few}"),
                _ => format!("{n} {many}"),
            }
        }
        _ => unreachable!(),
    }
}

/// True when most letters in the text are Arabic script.
pub fn is_mostly_arabic(text: &str) -> bool {
    let (mut arabic, mut letters) = (0usize, 0usize);
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        letters += 1;
        if matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
        {
            arabic += 1;
        }
    }
    letters > 0 && arabic * 2 >= letters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_language_order() {
        assert_eq!(Lang::from_accept_language("sw-KE,ar-TN;q=0.9,en;q=0.8"), Some(Lang::Ar));
        assert_eq!(Lang::from_accept_language("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_accept_language("de"), Some(Lang::De));
        assert_eq!(Lang::from_accept_language("sw,xx"), None);
        assert_eq!(Lang::parse("zh-Hans-CN"), Some(Lang::Zh));
        assert_eq!(Lang::parse("pt_BR"), Some(Lang::Pt));
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration(3 * 3600 + 20 * 60, Lang::En), "3 hours and 20 minutes");
        assert_eq!(duration(3600, Lang::En), "1 hour");
        assert_eq!(duration(2 * 3600 + 60, Lang::Ar), "ساعتين ودقيقة");
        assert_eq!(duration(11 * 3600 + 5 * 60, Lang::Ar), "11 ساعة و5 دقائق");
        assert_eq!(duration(30, Lang::Fr), "1 minute");
    }

    #[test]
    fn arabic_detection() {
        assert!(is_mostly_arabic("مرحبا، كيف حالك؟ write"));
        assert!(!is_mostly_arabic("Hello there, مرحبا"));
        assert!(!is_mostly_arabic("12345"));
    }

    #[test]
    fn every_language_has_every_message() {
        for (lang, code) in ALL {
            for msg in ALL_MSGS {
                let t = text(msg, lang, Some(2 * 3600 + 5 * 60));
                assert!(!t.contains("{w}") && !t.contains("{n}"), "{code}: {t}");
                if !matches!(lang, Lang::En | Lang::Ar | Lang::Fr) {
                    assert!(lookup(lang, key(msg)).is_some(), "{code} is missing {}", key(msg));
                }
            }
        }
    }

    #[test]
    fn quota_message_in_arabic() {
        let t = text(Msg::UserQuota, Lang::Ar, Some(5 * 3600));
        assert!(t.contains("5 ساعات"), "{t}");
    }
}

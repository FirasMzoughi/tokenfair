//! End-user messages in English, Arabic and French.
//! The person using an app should never see a raw "429".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ar,
    Fr,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ar => "ar",
            Lang::Fr => "fr",
        }
    }

    pub fn parse(code: &str) -> Option<Lang> {
        let primary = code.trim().split(['-', '_']).next()?.to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Lang::En),
            "ar" => Some(Lang::Ar),
            "fr" => Some(Lang::Fr),
            _ => None,
        }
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
}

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
        }
    }
}

/// Text for the end user. `wait_secs` fills "in 3 hours and 20 minutes".
pub fn text(msg: Msg, lang: Lang, wait_secs: Option<i64>) -> String {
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
    };
    parts.join(joiner)
}

fn unit(n: i64, hour: bool, lang: Lang) -> String {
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
        assert_eq!(Lang::from_accept_language("de-DE,ar-TN;q=0.9,en;q=0.8"), Some(Lang::Ar));
        assert_eq!(Lang::from_accept_language("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_accept_language("de"), None);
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
    fn quota_message_in_arabic() {
        let t = text(Msg::UserQuota, Lang::Ar, Some(5 * 3600));
        assert!(t.contains("5 ساعات"), "{t}");
    }
}

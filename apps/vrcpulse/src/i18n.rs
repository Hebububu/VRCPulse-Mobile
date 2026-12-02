//! App language: English, Korean, Japanese (design: docs/designs/i18n.md).
//!
//! dioxus-i18n's `I18n` is the only owner of the current language. `AppLocale` is a
//! plain value type. Startup applies the saved choice (or the device language) without
//! saving; only the Settings row calls `set_locale`, which also saves, so startup can
//! never overwrite a saved choice. Native builds store the choice in the engine;
//! the browser demo keeps it in localStorage alongside the theme.
//!
//! All translation goes through `translate`: views use `tr!("key", name: value)` and
//! mappers return a `Msg` that views pass to `render`. A key missing from Korean or
//! Japanese falls back to English (dioxus-i18n loads English underneath); a key missing
//! everywhere shows the key and logs it instead of panicking like `t!` does.

use dioxus::prelude::*;
use dioxus_i18n::fluent::{FluentArgs, FluentValue};
use dioxus_i18n::prelude::{i18n, use_init_i18n, I18nConfig};
use dioxus_i18n::unic_langid::{langid, LanguageIdentifier};

use vrc_protocol::{Access, OffsetDateTime, TrustRank};

use crate::auth::{AppError, LoginError, Notice, TwoFactorKind};
use crate::live_friends::{LivePlace, LiveWorld};
use crate::mock::Status;
use crate::theme::ThemePref;

pub const EN_FTL: &str = include_str!("../locales/en.ftl");
pub const KO_FTL: &str = include_str!("../locales/ko.ftl");
pub const JA_FTL: &str = include_str!("../locales/ja.ftl");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppLocale {
    En,
    Ko,
    Ja,
}

impl AppLocale {
    pub const ALL: [AppLocale; 3] = [AppLocale::En, AppLocale::Ko, AppLocale::Ja];

    /// The code saved in localStorage and set on `<html lang>`.
    pub fn as_str(self) -> &'static str {
        match self {
            AppLocale::En => "en",
            AppLocale::Ko => "ko",
            AppLocale::Ja => "ja",
        }
    }

    /// Exact saved codes only; anything else counts as "nothing saved".
    pub fn parse(value: &str) -> Option<Self> {
        AppLocale::ALL.into_iter().find(|l| l.as_str() == value)
    }

    pub fn langid(self) -> LanguageIdentifier {
        match self {
            AppLocale::En => langid!("en"),
            AppLocale::Ko => langid!("ko"),
            AppLocale::Ja => langid!("ja"),
        }
    }

    fn from_langid(id: &LanguageIdentifier) -> Self {
        AppLocale::parse(id.language.as_str()).unwrap_or(AppLocale::En)
    }

    /// Each language always shows in its own script, whatever the current language is.
    pub fn native_name(self) -> &'static str {
        match self {
            AppLocale::En => "English",
            AppLocale::Ko => "한국어",
            AppLocale::Ja => "日本語",
        }
    }
}

/// Picks the startup language. A recognized saved choice wins. Otherwise (nothing
/// saved, or a code we don't support) the device language decides: any `ko*` tag is
/// Korean, `ja*` is Japanese, everything else is English.
pub fn detect(saved: Option<&str>, device: &str) -> AppLocale {
    if let Some(locale) = saved.and_then(AppLocale::parse) {
        return locale;
    }
    let primary = device.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    match primary.as_str() {
        "ko" => AppLocale::Ko,
        "ja" => AppLocale::Ja,
        _ => AppLocale::En,
    }
}

/// Sets up translations for the whole app and applies the saved or device language.
pub fn use_i18n_provider() {
    let mut i18n = use_init_i18n(|| {
        I18nConfig::new(AppLocale::En.langid())
            .with_fallback(AppLocale::En.langid())
            .with_locale((AppLocale::En.langid(), EN_FTL))
            .with_locale((AppLocale::Ko.langid(), KO_FTL))
            .with_locale((AppLocale::Ja.langid(), JA_FTL))
    });

    // Load the saved choice once; until it arrives the first frame is English.
    use_hook(move || {
        let preference = crate::preferences::Preference::Language;
        let version = preference.version();
        spawn(async move {
            let key = preference.browser_key();
            let mut ev = document::eval(&format!(
                "let v = null; try {{ v = localStorage.getItem('{key}'); }} catch (e) {{}} \
                 dioxus.send([v || '', navigator.language || '']);"
            ));
            if let Ok((saved, device)) = ev.recv::<(String, String)>().await {
                let legacy = AppLocale::parse(&saved).map(|_| saved);
                let saved = preference.load(legacy).await;
                if preference.version() == version {
                    i18n.set_language(detect(saved.as_deref(), &device).langid());
                }
            }
        });
    });

    // `<html lang>` picks the right CJK glyphs and the per-language font stack.
    use_effect(move || {
        let code = current_locale().as_str();
        document::eval(&format!("document.documentElement.lang = '{code}';"));
    });
}

pub fn current_locale() -> AppLocale {
    AppLocale::from_langid(&i18n().language())
}

/// Switches the language and saves the choice. Call from the Settings row only.
pub fn set_locale(locale: AppLocale) {
    i18n().set_language(locale.langid());
    crate::preferences::Preference::Language.save(locale.as_str());
}

/// The one function that turns a key into text.
pub fn translate(key: &str, args: Option<&FluentArgs>) -> String {
    match i18n().try_translate_with_args(key, args) {
        Ok(text) => text,
        Err(e) => {
            dioxus::logger::tracing::warn!("missing translation {key}: {e}");
            key.to_string()
        }
    }
}

/// `tr!("key")` or `tr!("key", name: value, ...)`. The key must be a string literal
/// so the key check in the tests can find every key the app uses.
macro_rules! tr {
    ($key:literal) => {
        $crate::i18n::translate($key, None)
    };
    ($key:literal, $($name:ident : $value:expr),+ $(,)?) => {{
        let mut args = ::dioxus_i18n::fluent::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::i18n::translate($key, Some(&args))
    }};
}
pub(crate) use tr;

/// A message to translate at render time: what mappers return and state can hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    pub key: &'static str,
    pub args: Vec<(&'static str, FluentValue<'static>)>,
}

impl Msg {
    pub fn new(key: &'static str) -> Self {
        Msg { key, args: Vec::new() }
    }

    pub fn arg(mut self, name: &'static str, value: impl Into<FluentValue<'static>>) -> Self {
        self.args.push((name, value.into()));
        self
    }

    fn fluent_args(&self) -> Option<FluentArgs<'static>> {
        if self.args.is_empty() {
            return None;
        }
        let mut args = FluentArgs::new();
        for (name, value) in &self.args {
            args.set(*name, value.clone());
        }
        Some(args)
    }
}

pub fn render(msg: &Msg) -> String {
    translate(msg.key, msg.fluent_args().as_ref())
}

pub fn theme_label(pref: ThemePref) -> Msg {
    Msg::new(match pref {
        ThemePref::System => "theme-system",
        ThemePref::Light => "theme-light",
        ThemePref::Dark => "theme-dark",
    })
}

pub fn app_error_message(e: &AppError) -> Msg {
    match e {
        AppError::InvalidCredentials(m) if !m.is_empty() => Msg::new("error-server-text").arg("text", m.clone()),
        AppError::InvalidCredentials(_) => Msg::new("error-invalid-credentials"),
        AppError::CodeRejected => Msg::new("error-code-rejected"),
        AppError::UnsupportedTwoFactor => Msg::new("error-unsupported-two-factor"),
        AppError::SessionExpired => Msg::new("error-session-expired"),
        AppError::StoreLocked => Msg::new("error-store-locked"),
        AppError::StoreFailed => Msg::new("error-store-failed"),
        AppError::Network => Msg::new("error-network"),
        AppError::RateLimited => Msg::new("error-rate-limited"),
        AppError::RetryAfter(seconds) => Msg::new("error-retry-after").arg("n", *seconds as f64),
        AppError::SessionChanged => Msg::new("error-session-changed"),
        AppError::Server(m) => Msg::new("error-server").arg("message", m.clone()),
        AppError::Unexpected => Msg::new("error-unexpected"),
        AppError::NoSession => Msg::new("error-no-session"),
        AppError::ClientStart => Msg::new("error-client-start"),
        AppError::Internal => Msg::new("error-internal"),
    }
}

/// A notice is one message, or a lead-in followed by the error that caused it.
pub fn notice_message(n: &Notice) -> Vec<Msg> {
    match n {
        Notice::NotSaved => vec![Msg::new("notice-not-saved")],
        Notice::MemoryOnly => vec![Msg::new("notice-memory-only")],
        Notice::SessionExpired => vec![Msg::new("notice-session-expired")],
        Notice::RestoreFailed(e) => vec![app_error_message(e)],
        Notice::SignOutFailed(e) => vec![Msg::new("notice-sign-out-failed"), app_error_message(e)],
    }
}

/// Renders several messages as one line, separated by spaces.
pub fn render_all(msgs: &[Msg]) -> String {
    msgs.iter().map(render).collect::<Vec<_>>().join(" ")
}

pub fn login_error_message(e: &LoginError) -> Msg {
    match e {
        LoginError::MissingCredentials => Msg::new("login-missing-credentials"),
        LoginError::InvalidCode(kind) => two_factor_invalid_message(*kind),
        LoginError::Backend(e) => app_error_message(e),
    }
}

/// `name` is the account the code is for; the email prompt doesn't show it.
pub fn two_factor_prompt(kind: TwoFactorKind, name: &str) -> Msg {
    match kind {
        TwoFactorKind::Totp => Msg::new("two-factor-prompt-totp").arg("name", name.to_string()),
        TwoFactorKind::EmailOtp => Msg::new("two-factor-prompt-email"),
        TwoFactorKind::Recovery => Msg::new("two-factor-prompt-recovery").arg("name", name.to_string()),
    }
}

pub fn two_factor_field_label(kind: TwoFactorKind) -> Msg {
    Msg::new(match kind {
        TwoFactorKind::Recovery => "two-factor-field-recovery",
        TwoFactorKind::Totp | TwoFactorKind::EmailOtp => "two-factor-field-code",
    })
}

/// Label for the "use this method instead" button.
pub fn two_factor_switch_label(kind: TwoFactorKind) -> Msg {
    Msg::new(match kind {
        TwoFactorKind::Totp => "two-factor-switch-totp",
        TwoFactorKind::EmailOtp => "two-factor-switch-email",
        TwoFactorKind::Recovery => "two-factor-switch-recovery",
    })
}

pub fn two_factor_invalid_message(kind: TwoFactorKind) -> Msg {
    Msg::new(match kind {
        TwoFactorKind::Totp => "two-factor-invalid-totp",
        TwoFactorKind::EmailOtp => "two-factor-invalid-email",
        TwoFactorKind::Recovery => "two-factor-invalid-recovery",
    })
}

/// The current time. Views and stores call this, never `OffsetDateTime::now_utc()`:
/// on wasm32 that reaches `SystemTime::now()`, which panics in the browser.
pub fn now() -> OffsetDateTime {
    #[cfg(target_arch = "wasm32")]
    {
        let nanos = (js_sys::Date::now() * 1_000_000.0) as i128;
        OffsetDateTime::from_unix_timestamp_nanos(nanos).unwrap_or(OffsetDateTime::UNIX_EPOCH)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        OffsetDateTime::now_utc()
    }
}

/// "just now", "5 min ago", "3 h ago", "2 d ago", then an absolute date after 30 days.
/// A time in the future (clock skew) reads as "just now".
pub fn time_since(then: OffsetDateTime, now: OffsetDateTime) -> Msg {
    let secs = (now - then).whole_seconds().max(0);
    let n = |unit: i64| FluentValue::from(secs / unit);
    match secs {
        0..=59 => Msg::new("time-just-now"),
        60..=3599 => Msg::new("time-minutes-ago").arg("n", n(60)),
        3600..=86_399 => Msg::new("time-hours-ago").arg("n", n(3600)),
        _ if secs < 30 * 86_400 => Msg::new("time-days-ago").arg("n", n(86_400)),
        _ => date_label(then),
    }
}

/// A calendar date, `YYYY-MM-DD` in every language.
pub fn date_label(t: OffsetDateTime) -> Msg {
    Msg::new("time-date").arg("date", format!("{:04}-{:02}-{:02}", t.year(), u8::from(t.month()), t.day()))
}

pub fn status_label(s: Status) -> Msg {
    Msg::new(match s {
        Status::JoinMe => "status-join-me",
        Status::Online => "status-online",
        Status::AskMe => "status-ask-me",
        Status::Busy => "status-busy",
        Status::Offline => "status-offline",
    })
}

pub fn trust_label(t: TrustRank) -> Msg {
    Msg::new(match t {
        TrustRank::Visitor => "trust-visitor",
        TrustRank::New => "trust-new",
        TrustRank::User => "trust-user",
        TrustRank::Known => "trust-known",
        TrustRank::Trusted => "trust-trusted",
    })
}

pub fn access_label(a: Access) -> Msg {
    Msg::new(match a {
        Access::Public => "access-public",
        Access::FriendsPlus => "access-friends-plus",
        Access::Friends => "access-friends",
        Access::InvitePlus => "access-invite-plus",
        Access::Invite => "access-invite",
        Access::GroupPublic => "access-group-public",
        Access::GroupPlus => "access-group-plus",
        Access::Group => "access-group",
    })
}

/// Where someone is, as a short label for rows. Instances use [`place_title`].
pub fn place_label(place: &LivePlace) -> Option<Msg> {
    Some(Msg::new(match place {
        LivePlace::Instance { .. } => return None,
        LivePlace::Private => "place-private",
        LivePlace::Traveling => "place-traveling",
        LivePlace::Website => "place-website",
        LivePlace::Offline { .. } => "place-offline",
    }))
}

/// Instance header: "World · Access · Region" once the world is known, otherwise
/// "Access · Region · #1201". Other places use their row label.
pub fn place_title(place: &LivePlace, world: Option<&LiveWorld>) -> String {
    match place {
        LivePlace::Instance { access, region, instance_no, .. } => {
            let mut parts: Vec<String> = Vec::new();
            let name = world.map(|w| w.name.as_str()).filter(|n| !n.is_empty());
            if let Some(n) = name {
                parts.push(n.to_string());
            }
            parts.push(render(&access_label(*access)));
            if let Some(r) = region {
                parts.push(r.clone());
            }
            if name.is_none() && !instance_no.is_empty() {
                parts.push(format!("#{instance_no}"));
            }
            parts.join(" · ")
        }
        other => place_label(other).map(|m| render(&m)).unwrap_or_default(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use fluent_bundle::{FluentBundle, FluentResource};
    use fluent_syntax::ast;
    use std::collections::{BTreeMap, BTreeSet};

    const FILES: [(&str, &str); 3] = [("en", EN_FTL), ("ko", KO_FTL), ("ja", JA_FTL)];

    fn parse(name: &str, source: &'static str) -> ast::Resource<&'static str> {
        fluent_syntax::parser::parse(source).unwrap_or_else(|(_, errors)| panic!("{name}.ftl has parse errors: {errors:#?}"))
    }

    /// Message id -> the `$variables` it uses.
    fn messages(name: &str, source: &'static str) -> BTreeMap<&'static str, BTreeSet<&'static str>> {
        fn walk_pattern<'s>(pattern: &ast::Pattern<&'s str>, vars: &mut BTreeSet<&'s str>) {
            for element in &pattern.elements {
                if let ast::PatternElement::Placeable { expression } = element {
                    walk_expression(expression, vars);
                }
            }
        }
        fn walk_expression<'s>(expression: &ast::Expression<&'s str>, vars: &mut BTreeSet<&'s str>) {
            match expression {
                ast::Expression::Select { selector, variants } => {
                    walk_inline(selector, vars);
                    for variant in variants {
                        walk_pattern(&variant.value, vars);
                    }
                }
                ast::Expression::Inline(inline) => walk_inline(inline, vars),
            }
        }
        fn walk_inline<'s>(inline: &ast::InlineExpression<&'s str>, vars: &mut BTreeSet<&'s str>) {
            match inline {
                ast::InlineExpression::VariableReference { id } => {
                    vars.insert(id.name);
                }
                ast::InlineExpression::Placeable { expression } => walk_expression(expression, vars),
                ast::InlineExpression::FunctionReference { arguments, .. } => {
                    for arg in &arguments.positional {
                        walk_inline(arg, vars);
                    }
                    for arg in &arguments.named {
                        walk_inline(&arg.value, vars);
                    }
                }
                _ => {}
            }
        }

        let mut out = BTreeMap::new();
        for entry in parse(name, source).body {
            if let ast::Entry::Message(message) = entry {
                let mut vars = BTreeSet::new();
                if let Some(value) = &message.value {
                    walk_pattern(value, &mut vars);
                }
                for attribute in &message.attributes {
                    walk_pattern(&attribute.value, &mut vars);
                }
                assert!(out.insert(message.id.name, vars).is_none(), "{name}.ftl defines {} twice", message.id.name);
            }
        }
        out
    }

    // Tests 1 and 2: every file parses, and all three define exactly the same keys.
    #[test]
    fn locales_define_the_same_keys() {
        let en: BTreeSet<_> = messages("en", EN_FTL).into_keys().collect();
        for (name, source) in FILES {
            let keys: BTreeSet<_> = messages(name, source).into_keys().collect();
            let missing: Vec<_> = en.difference(&keys).collect();
            let extra: Vec<_> = keys.difference(&en).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{name}.ftl: missing {missing:?}, not in en.ftl {extra:?}");
        }
    }

    // Test 3: a message uses the same variables in every language.
    #[test]
    fn locales_use_the_same_variables() {
        let en = messages("en", EN_FTL);
        for (name, source) in FILES {
            for (key, vars) in messages(name, source) {
                if let Some(en_vars) = en.get(key) {
                    assert_eq!(&vars, en_vars, "{name}.ftl `{key}` uses different variables than en.ftl");
                }
            }
        }
    }

    // Test 4: every key the source uses exists in en.ftl. `tr!` only accepts literals
    // (a compile error otherwise); `Msg::new` must be given one too.
    #[test]
    fn every_key_used_in_source_exists() {
        fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    rust_files(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let defined: BTreeSet<_> = messages("en", EN_FTL).into_keys().collect();
        let mut files = Vec::new();
        rust_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);

        let mut used = 0;
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            let code = text.split("#[cfg(test)]").next().unwrap();
            for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
                let mut keys = Vec::new();
                for opener in ["tr!(", "Msg::new("] {
                    for (at, _) in line.match_indices(opener) {
                        // Skip longer names that end the same way (`include_str!(`).
                        if line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        let rest = line[at + opener.len()..].trim_start();
                        match rest.strip_prefix('"') {
                            Some(r) => keys.push(r.split('"').next().unwrap()),
                            // `Msg::new(match pref { ... })`: the arms below hold the keys.
                            None if rest.starts_with("match") => {}
                            None => panic!("{}: `{opener}` needs a literal key: {line}", file.display()),
                        }
                    }
                }
                // Mapper match arms (mappers live in this file): `ThemePref::Dark => "theme-dark",`
                let in_mappers = file.ends_with("i18n.rs");
                if let Some((_, arm)) = line.split_once("=> \"").filter(|_| in_mappers) {
                    let key = arm.split('"').next().unwrap();
                    if key.contains('-') && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                        keys.push(key);
                    }
                }
                for key in keys {
                    used += 1;
                    assert!(defined.contains(key), "{}: key `{key}` is not in en.ftl", file.display());
                }
            }
        }
        assert!(used > 0, "found no keys; the scan is broken");
    }

    // Test 5: startup language choice.
    #[test]
    fn startup_language() {
        let rows = [
            (Some("ko"), "en-US", AppLocale::Ko),
            (Some("ja"), "ko-KR", AppLocale::Ja),
            (Some("en"), "ja-JP", AppLocale::En),
            (None, "ko-KR", AppLocale::Ko),
            (None, "ko", AppLocale::Ko),
            (None, "ja", AppLocale::Ja),
            (None, "JA-jp", AppLocale::Ja),
            (None, "zh-TW", AppLocale::En),
            (None, "", AppLocale::En),
            (Some("fr"), "ja-JP", AppLocale::Ja),
            (Some("KO"), "en-US", AppLocale::En),
        ];
        for (saved, device, want) in rows {
            assert_eq!(detect(saved, device), want, "saved {saved:?}, device {device:?}");
        }
    }

    /// Resolves a `Msg` the way the app does, without a Dioxus runtime.
    pub(crate) fn resolve(locale: AppLocale, msg: &Msg) -> String {
        let mut bundle = FluentBundle::new(vec![locale.langid()]);
        bundle.set_use_isolating(false);
        bundle.add_resource(FluentResource::try_new(EN_FTL.to_string()).unwrap()).unwrap();
        let own = match locale {
            AppLocale::En => None,
            AppLocale::Ko => Some(KO_FTL),
            AppLocale::Ja => Some(JA_FTL),
        };
        if let Some(own) = own {
            bundle.add_resource_overriding(FluentResource::try_new(own.to_string()).unwrap());
        }
        let message = bundle.get_message(msg.key).unwrap_or_else(|| panic!("no message {}", msg.key));
        let mut errors = vec![];
        let text = bundle.format_pattern(message.value().unwrap(), msg.fluent_args().as_ref(), &mut errors).into_owned();
        assert!(errors.is_empty(), "{}: {errors:?}", msg.key);
        text
    }

    // Test 6: every mapped value has text in every language.
    #[test]
    fn every_mapped_value_resolves_in_every_language() {
        let errors = all_app_errors();
        let kinds = [TwoFactorKind::Totp, TwoFactorKind::EmailOtp, TwoFactorKind::Recovery];
        let mut msgs: Vec<Msg> = errors.iter().map(app_error_message).collect();
        for e in &errors {
            msgs.extend(notice_message(&Notice::RestoreFailed(e.clone())));
            msgs.extend(notice_message(&Notice::SignOutFailed(e.clone())));
        }
        for n in [Notice::NotSaved, Notice::MemoryOnly, Notice::SessionExpired] {
            msgs.extend(notice_message(&n));
        }
        msgs.push(login_error_message(&LoginError::MissingCredentials));
        for k in kinds {
            msgs.extend([
                two_factor_prompt(k, "Ari"),
                two_factor_field_label(k),
                two_factor_switch_label(k),
                two_factor_invalid_message(k),
                login_error_message(&LoginError::InvalidCode(k)),
            ]);
        }
        for s in [Status::JoinMe, Status::Online, Status::AskMe, Status::Busy, Status::Offline] {
            msgs.push(status_label(s));
        }
        for r in [TrustRank::Visitor, TrustRank::New, TrustRank::User, TrustRank::Known, TrustRank::Trusted] {
            msgs.push(trust_label(r));
        }
        for a in [
            Access::Public,
            Access::FriendsPlus,
            Access::Friends,
            Access::InvitePlus,
            Access::Invite,
            Access::GroupPublic,
            Access::GroupPlus,
            Access::Group,
        ] {
            msgs.push(access_label(a));
        }
        for p in [LivePlace::Private, LivePlace::Traveling, LivePlace::Website, LivePlace::Offline { last_seen: None }] {
            msgs.extend(place_label(&p));
        }
        let t0 = OffsetDateTime::UNIX_EPOCH;
        for secs in [0u64, 90, 7200, 3 * 86_400, 90 * 86_400] {
            msgs.push(time_since(t0, t0 + std::time::Duration::from_secs(secs)));
        }
        for locale in AppLocale::ALL {
            for msg in &msgs {
                assert!(!resolve(locale, msg).trim().is_empty(), "{locale:?}: {} is empty", msg.key);
            }
        }
    }

    pub(crate) fn all_app_errors() -> Vec<AppError> {
        vec![
            AppError::InvalidCredentials(String::new()),
            AppError::InvalidCredentials("Invalid Username/Email or Password".into()),
            AppError::CodeRejected,
            AppError::UnsupportedTwoFactor,
            AppError::SessionExpired,
            AppError::StoreLocked,
            AppError::StoreFailed,
            AppError::Network,
            AppError::RateLimited,
            AppError::Server("Forbidden".into()),
            AppError::Unexpected,
            AppError::NoSession,
            AppError::ClientStart,
            AppError::Internal,
        ]
    }

    // Test 7: English stays word for word what AuthError::user_message() said before
    // the move to en.ftl. Intentional changes: Unexpected and NoSession used to read
    // "VRChat returned an error: unexpected response" / "...: VRChat didn't return a
    // session"; ClientStart dropped the engine's detail (now logged).
    #[test]
    fn english_error_text_is_unchanged() {
        let rows = [
            (AppError::InvalidCredentials(String::new()), "Wrong username or password."),
            (AppError::InvalidCredentials("Invalid Username/Email or Password".into()), "Invalid Username/Email or Password"),
            (AppError::CodeRejected, "That code didn't work. Check it and try again."),
            (
                AppError::UnsupportedTwoFactor,
                "Your account only offers a sign-in method VRCPulse doesn't support yet. Turn on an authenticator app or email codes in VRChat.",
            ),
            (AppError::SessionExpired, "Your sign-in timed out. Enter your password again."),
            (AppError::StoreLocked, "Secure storage is locked. Unlock your device and try again."),
            (AppError::StoreFailed, "Secure storage on this device isn't working."),
            (AppError::Network, "Can't reach VRChat. Check your connection and try again."),
            (AppError::RateLimited, "VRChat is limiting requests. Wait a minute and try again."),
            (AppError::Server("Forbidden".into()), "VRChat returned an error: Forbidden"),
            (AppError::Unexpected, "VRChat sent a reply VRCPulse couldn't read. Try again."),
            (AppError::NoSession, "VRChat didn't start a session. Try signing in again."),
            (AppError::ClientStart, "Couldn't start the VRChat client."),
            (AppError::Internal, "Something went wrong. Try again."),
        ];
        for (e, want) in rows {
            assert_eq!(resolve(AppLocale::En, &app_error_message(&e)), want, "{e:?}");
        }
        let notices = [
            (Notice::NotSaved, "Signed in, but this device couldn't save the session. You'll need to sign in again next time."),
            (Notice::MemoryOnly, "Signed in until the app closes. You'll need to sign in again next time."),
            (Notice::SessionExpired, "Your session expired. Sign in again."),
            (Notice::SignOutFailed(AppError::Network), "Sign-out didn't finish: Can't reach VRChat. Check your connection and try again."),
        ];
        for (n, want) in notices {
            let text: Vec<_> = notice_message(&n).iter().map(|m| resolve(AppLocale::En, m)).collect();
            assert_eq!(text.join(" "), want, "{n:?}");
        }
    }

    #[test]
    fn theme_labels_resolve_in_every_language() {
        assert_eq!(resolve(AppLocale::En, &theme_label(ThemePref::Dark)), "Dark");
        for locale in AppLocale::ALL {
            for pref in ThemePref::ALL {
                assert!(!resolve(locale, &theme_label(pref)).is_empty());
            }
        }
    }

    #[test]
    fn time_since_buckets() {
        let t0 = OffsetDateTime::UNIX_EPOCH;
        let at = |secs: u64| t0 + std::time::Duration::from_secs(secs);
        let en = |m: Msg| resolve(AppLocale::En, &m);
        assert_eq!(en(time_since(t0, at(0))), "just now");
        assert_eq!(en(time_since(at(100), t0)), "just now", "future reads as now");
        assert_eq!(en(time_since(t0, at(59))), "just now");
        assert_eq!(en(time_since(t0, at(60))), "1 min ago");
        assert_eq!(en(time_since(t0, at(3599))), "59 min ago");
        assert_eq!(en(time_since(t0, at(3600))), "1 h ago");
        assert_eq!(en(time_since(t0, at(86_399))), "23 h ago");
        assert_eq!(en(time_since(t0, at(86_400))), "1 d ago");
        assert_eq!(en(time_since(t0, at(29 * 86_400))), "29 d ago");
        assert_eq!(en(time_since(t0, at(30 * 86_400))), "1970-01-01");
        assert_eq!(resolve(AppLocale::Ko, &time_since(t0, at(7200))), "2시간 전");
        assert_eq!(resolve(AppLocale::Ja, &time_since(t0, at(7200))), "2時間前");
    }
}

//! App language: English, Korean, Japanese (design: docs/designs/i18n.md).
//!
//! dioxus-i18n's `I18n` is the only owner of the current language. `AppLocale` is a
//! plain value type. Startup applies the saved choice (or the device language) without
//! saving; only the Settings row calls `set_locale`, which also saves, so startup can
//! never overwrite a saved choice. The choice lives in localStorage under
//! `vrcpulse.locale`, next to the theme.
//!
//! All translation goes through `translate`: views use `tr!("key", name: value)` and
//! mappers return a `Msg` that views pass to `render`. A key missing from Korean or
//! Japanese falls back to English (dioxus-i18n loads English underneath); a key missing
//! everywhere shows the key and logs it instead of panicking like `t!` does.

use dioxus::prelude::*;
use dioxus_i18n::fluent::{FluentArgs, FluentValue};
use dioxus_i18n::prelude::{i18n, use_init_i18n, I18nConfig};
use dioxus_i18n::unic_langid::{langid, LanguageIdentifier};

use crate::theme::ThemePref;

const STORAGE_KEY: &str = "vrcpulse.locale";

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
        spawn(async move {
            let mut ev = document::eval(&format!(
                "let v = null; try {{ v = localStorage.getItem('{STORAGE_KEY}'); }} catch (e) {{}} \
                 dioxus.send([v || '', navigator.language || '']);"
            ));
            if let Ok((saved, device)) = ev.recv::<(String, String)>().await {
                let saved = Some(saved.as_str()).filter(|s| !s.is_empty());
                i18n.set_language(detect(saved, &device).langid());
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
    let code = locale.as_str();
    document::eval(&format!("try {{ localStorage.setItem('{STORAGE_KEY}', '{code}'); }} catch (e) {{}}"));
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

    #[allow(dead_code)] // first used by the error mappers (Next Step 6)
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

#[cfg(test)]
mod tests {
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

    #[test]
    fn theme_labels_resolve_in_every_language() {
        assert_eq!(resolve(AppLocale::En, &theme_label(ThemePref::Dark)), "Dark");
        for locale in AppLocale::ALL {
            for pref in ThemePref::ALL {
                assert!(!resolve(locale, &theme_label(pref)).is_empty());
            }
        }
    }
}

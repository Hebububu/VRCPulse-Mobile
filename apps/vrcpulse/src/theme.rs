//! Light/dark theme. `System` follows the phone's setting through the CSS
//! `prefers-color-scheme` media query; `Light`/`Dark` override it.
//! Native builds store the choice in the engine; the web demo uses localStorage.

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::System, ThemePref::Light, ThemePref::Dark];

    pub fn as_str(self) -> &'static str {
        match self {
            ThemePref::System => "system",
            ThemePref::Light => "light",
            ThemePref::Dark => "dark",
        }
    }

    fn parse(value: &str) -> Self {
        match value {
            "light" => ThemePref::Light,
            "dark" => ThemePref::Dark,
            _ => ThemePref::System,
        }
    }
}

/// Provides the theme signal to the whole app, applies it to `<html data-theme>`,
/// and loads the saved choice once at startup.
pub fn use_theme_provider() -> Signal<ThemePref> {
    let mut theme = use_context_provider(|| Signal::new(ThemePref::System));

    // Load the saved preference once. Until it arrives, CSS follows the system setting.
    use_hook(move || {
        let preference = crate::preferences::Preference::Theme;
        let version = preference.version();
        spawn(async move {
            let key = preference.browser_key();
            let mut ev = document::eval(&format!(
                "let v = null; try {{ v = localStorage.getItem('{key}'); }} catch (e) {{}} dioxus.send(v || '');"
            ));
            if let Ok(saved) = ev.recv::<String>().await {
                let legacy = matches!(saved.as_str(), "light" | "dark" | "system").then_some(saved);
                let saved = preference.load(legacy).await;
                if preference.version() == version {
                    theme.set(ThemePref::parse(saved.as_deref().unwrap_or_default()));
                }
            }
        });
    });

    // Reflect the current preference on the root element.
    use_effect(move || {
        let value = theme().as_str();
        document::eval(&format!("document.documentElement.dataset.theme = '{value}';"));
    });

    theme
}

/// Changes the theme and saves the choice. Call from user actions only, so the
/// startup load can never overwrite a saved choice with the default.
pub fn set_theme(mut theme: Signal<ThemePref>, pref: ThemePref) {
    theme.set(pref);
    crate::preferences::Preference::Theme.save(pref.as_str());
}

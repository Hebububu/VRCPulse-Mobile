//! Native reads import legacy WebView preferences without overwriting a saved
//! choice. The browser demo keeps using localStorage.

use dioxus::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy)]
pub enum Preference {
    Language,
    Theme,
}

impl Preference {
    pub fn browser_key(self) -> &'static str {
        match self {
            Self::Language => "vrcpulse.locale",
            Self::Theme => "vrcpulse.theme",
        }
    }

    fn revision(self) -> &'static AtomicU32 {
        static LANGUAGE: AtomicU32 = AtomicU32::new(0);
        static THEME: AtomicU32 = AtomicU32::new(0);
        match self {
            Self::Language => &LANGUAGE,
            Self::Theme => &THEME,
        }
    }

    pub fn version(self) -> u32 {
        self.revision().load(Ordering::Relaxed)
    }

    pub async fn load(self, legacy: Option<String>) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        match native::store().load(self.into(), legacy.clone()).await {
            Ok(value) => return value,
            Err(error) => dioxus::logger::tracing::warn!("couldn't read native preferences: {error}"),
        }
        legacy
    }

    pub fn save(self, value: &'static str) {
        self.revision().fetch_add(1, Ordering::Relaxed);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let saved = native::store().save(self.into(), value);
            spawn(async move {
                if let Err(error) = saved.await {
                    dioxus::logger::tracing::warn!("couldn't save native preference: {error}");
                }
            });
        }
        #[cfg(target_arch = "wasm32")]
        document::eval(&format!(
            "try {{ localStorage.setItem('{}', '{value}'); }} catch (e) {{}}",
            self.browser_key(),
        ));
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::{path::PathBuf, sync::OnceLock};
    use vrc_engine::settings::{Preference, SettingsStore};

    impl From<super::Preference> for Preference {
        fn from(pref: super::Preference) -> Self {
            match pref {
                super::Preference::Language => Self::Language,
                super::Preference::Theme => Self::Theme,
            }
        }
    }

    pub fn store() -> &'static SettingsStore {
        static SETTINGS: OnceLock<SettingsStore> = OnceLock::new();
        SETTINGS.get_or_init(|| SettingsStore::start(database_path))
    }

    fn database_path() -> Option<PathBuf> {
        #[cfg(target_os = "android")]
        let dir = crate::auth::secure_store::files_dir().ok()?;
        #[cfg(not(target_os = "android"))]
        let dir = directories::ProjectDirs::from("com", "VRCPulse", "VRCPulse")?.data_local_dir().to_owned();
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir.join("settings.sqlite3"))
    }
}

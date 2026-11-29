use dioxus::prelude::*;

use crate::components::{BackLink, ChoiceRow, ConfirmSheet, Icon, IconName, KeyValue, NavRow, Section, SignOutRow, ToggleRow, Toast};
use crate::auth::use_auth;
use crate::i18n::{current_locale, render, set_locale, theme_label, tr, AppLocale};
use crate::theme::{set_theme, ThemePref};
use crate::Route;

/// App settings: appearance, language, alerts, data and privacy, avatar search, about.
#[component]
pub fn Settings() -> Element {
    let theme = use_context::<Signal<ThemePref>>();
    let record = use_signal(|| true);
    let keep_memos = use_signal(|| true);
    let mut provider = use_signal(String::new);
    let mut clear_open = use_signal(|| false);
    let mut toast = use_signal(|| None::<String>);
    let auth = use_auth();
    let (account_name, two_factor) = match auth.status.read().profile() {
        Some(p) => (p.display_name.clone(), p.two_factor_enabled),
        None => (String::new(), false),
    };
    let two_factor = if two_factor { tr!("common-on") } else { tr!("common-off") };
    let locale = current_locale();

    rsx! {
        BackLink { label: tr!("settings-back"), fallback: Route::Me {} }
        header { class: "page-header", h1 { {tr!("settings-title")} } }

        Section { title: tr!("settings-appearance"),
            for pref in ThemePref::ALL {
                ChoiceRow {
                    key: "{pref.as_str()}",
                    label: render(&theme_label(pref)),
                    selected: theme() == pref,
                    onselect: move |_| set_theme(theme, pref),
                    leading: rsx! {
                        Icon {
                            class: "row-icon",
                            size: 20,
                            name: match pref {
                                ThemePref::System => IconName::DeviceMobile,
                                ThemePref::Light => IconName::Sun,
                                ThemePref::Dark => IconName::Moon,
                            },
                        }
                    },
                }
            }
        }

        Section { title: tr!("settings-language"),
            for lang in AppLocale::ALL {
                ChoiceRow { key: "{lang.as_str()}", label: lang.native_name(), selected: locale == lang, onselect: move |_| set_locale(lang) }
            }
        }

        Section { title: tr!("settings-alerts"),
            NavRow { to: Route::AlertRules {}, label: tr!("settings-alert-rules"), sub: tr!("settings-alert-rules-sub") }
        }

        Section { title: tr!("settings-data-privacy"),
            ToggleRow { label: tr!("settings-record-activity"), hint: tr!("settings-record-activity-hint"), value: record }
            ToggleRow { label: tr!("settings-keep-memos"), value: keep_memos }
            button { class: "row action danger", onclick: move |_| clear_open.set(true),
                span { class: "row-main", {tr!("settings-clear-history")} }
            }
        }

        div { class: "section fields",
            label { class: "field",
                span { {tr!("settings-avatar-provider")} }
                input {
                    r#type: "url",
                    placeholder: "https://…",
                    value: "{provider}",
                    oninput: move |e| provider.set(e.value()),
                }
                p { class: "hint", {tr!("settings-avatar-provider-hint")} }
            }
        }

        Section { title: tr!("settings-account"),
            KeyValue { label: tr!("settings-signed-in-as"), value: account_name }
            KeyValue { label: tr!("settings-two-factor"), value: two_factor }
            SignOutRow {}
        }

        Section { title: tr!("settings-about"),
            KeyValue { label: tr!("settings-version"), value: env!("CARGO_PKG_VERSION") }
        }

        ConfirmSheet {
            open: clear_open,
            title: tr!("settings-clear-title"),
            message: tr!("settings-clear-message"),
            confirm_label: tr!("settings-clear-confirm"),
            danger: true,
            onconfirm: move |_| toast.set(Some(tr!("settings-cleared-toast"))),
        }
        Toast { msg: toast }
    }
}

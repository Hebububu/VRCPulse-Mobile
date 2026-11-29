use dioxus::prelude::*;

use crate::auth::use_auth;
use crate::components::{BackLink, ChoiceRow, ConfirmSheet, Icon, IconName, KeyValue, NavRow, Section, ToggleRow, Toast};
use crate::theme::{set_theme, ThemePref};
use crate::Route;

/// App settings: appearance, language, alerts, data and privacy, avatar search, about.
#[component]
pub fn Settings() -> Element {
    let theme = use_context::<Signal<ThemePref>>();
    let mut language = use_signal(|| "English");
    let record = use_signal(|| true);
    let keep_memos = use_signal(|| true);
    let mut provider = use_signal(String::new);
    let mut clear_open = use_signal(|| false);
    let mut toast = use_signal(|| None::<String>);
    let auth = use_auth();
    let nav = use_navigator();
    let mut sign_out_open = use_signal(|| false);
    let (account_name, two_factor) = match auth.status.read().profile() {
        Some(p) => (p.display_name.clone(), if p.two_factor_enabled { "On" } else { "Off" }),
        None => (String::new(), "Off"),
    };

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header", h1 { "Settings" } }

        Section { title: "Appearance",
            for pref in ThemePref::ALL {
                ChoiceRow {
                    key: "{pref.as_str()}",
                    label: pref.label(),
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

        Section { title: "Language",
            for lang in ["English", "한국어", "日本語"] {
                ChoiceRow { key: "{lang}", label: lang, selected: language() == lang, onselect: move |_| language.set(lang) }
            }
        }

        Section { title: "Alerts",
            NavRow { to: Route::AlertRules {}, label: "Alert rules", sub: "Who and what you get alerts for" }
        }

        Section { title: "Data and privacy",
            ToggleRow { label: "Record friend activity", hint: "Builds Feed and the Activity tab. Stays on this phone.", value: record }
            ToggleRow { label: "Keep memos on this phone", value: keep_memos }
            button { class: "row action danger", onclick: move |_| clear_open.set(true),
                span { class: "row-main", "Clear local history" }
            }
        }

        div { class: "section fields",
            label { class: "field",
                span { "Avatar search provider" }
                input {
                    r#type: "url",
                    placeholder: "https://…",
                    value: "{provider}",
                    oninput: move |e| provider.set(e.value()),
                }
                p { class: "hint", "VRChat has no avatar search. Add a provider URL to search avatars." }
            }
        }

        Section { title: "Account",
            KeyValue { label: "Signed in as", value: account_name }
            KeyValue { label: "Two-factor sign-in", value: two_factor }
            button { class: "row action danger", onclick: move |_| sign_out_open.set(true),
                span { class: "row-main", "Sign out" }
            }
        }

        Section { title: "About",
            KeyValue { label: "Version", value: env!("CARGO_PKG_VERSION") }
        }

        ConfirmSheet {
            open: clear_open,
            title: "Clear local history?",
            message: "Feed history, activity, and memos stored on this phone are deleted. This can't be undone.",
            confirm_label: "Clear",
            danger: true,
            onconfirm: move |_| toast.set(Some("Cleared (not connected yet)".into())),
        }
        ConfirmSheet {
            open: sign_out_open,
            title: "Sign out?",
            message: "You'll need your password and two-factor code to sign in again. Alerts stop until you do.",
            confirm_label: "Sign out",
            danger: true,
            onconfirm: move |_| {
                spawn(async move {
                    auth.sign_out().await;
                    nav.replace(Route::Login {});
                });
            },
        }
        Toast { msg: toast }
    }
}

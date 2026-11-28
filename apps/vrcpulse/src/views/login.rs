use dioxus::prelude::*;

use crate::Route;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Credentials,
    TwoFactor,
}

/// Sign-in screen. UI only for now: any non-empty username/password moves to the
/// 2FA step, and any 6-digit code signs in. No request is sent to VRChat yet.
#[component]
pub fn Login() -> Element {
    let nav = use_navigator();
    let mut step = use_signal(|| Step::Credentials);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut error = use_signal(|| None::<&'static str>);

    let submit_credentials = move |e: FormEvent| {
        e.prevent_default();
        if username.read().trim().is_empty() || password.read().is_empty() {
            error.set(Some("Enter your VRChat username and password."));
        } else {
            error.set(None);
            step.set(Step::TwoFactor);
        }
    };

    let submit_code = move |e: FormEvent| {
        e.prevent_default();
        let ok = { let c = code.read(); c.len() == 6 && c.chars().all(|ch| ch.is_ascii_digit()) };
        if ok {
            error.set(None);
            nav.replace(Route::Friends {});
        } else {
            error.set(Some("Enter the 6-digit code from your authenticator app."));
        }
    };

    rsx! {
        div { class: "login",
            div { class: "brand",
                div { class: "brand-mark", "VP" }
                h1 { "VRCPulse" }
                p { class: "lead", "Your VRChat friends, in your pocket." }
            }

            match step() {
                Step::Credentials => rsx! {
                    form { class: "fields", onsubmit: submit_credentials,
                        label { class: "field", span { "Username or email" }
                            input {
                                r#type: "text",
                                autocomplete: "username",
                                value: "{username}",
                                oninput: move |e| username.set(e.value()),
                            }
                        }
                        label { class: "field", span { "Password" }
                            input {
                                r#type: "password",
                                autocomplete: "current-password",
                                value: "{password}",
                                oninput: move |e| password.set(e.value()),
                            }
                        }
                        if let Some(msg) = error() {
                            p { class: "error", "{msg}" }
                        }
                        button { class: "btn primary block", r#type: "submit", "Sign in" }
                        p { class: "hint", "Your password is only used to sign in. VRCPulse keeps the session, never the password." }
                    }
                },
                Step::TwoFactor => rsx! {
                    form { class: "fields", onsubmit: submit_code,
                        p { class: "lead", "Enter the code from your authenticator app for "
                            strong { "{username}" }
                        }
                        label { class: "field", span { "Verification code" }
                            input {
                                r#type: "text",
                                inputmode: "numeric",
                                maxlength: "6",
                                autocomplete: "one-time-code",
                                value: "{code}",
                                oninput: move |e| code.set(e.value()),
                            }
                        }
                        if let Some(msg) = error() {
                            p { class: "error", "{msg}" }
                        }
                        button { class: "btn primary block", r#type: "submit", "Verify" }
                        button {
                            class: "btn ghost block",
                            r#type: "button",
                            onclick: move |_| {
                                error.set(None);
                                code.set(String::new());
                                step.set(Step::Credentials);
                            },
                            "Back"
                        }
                    }
                },
            }
        }
    }
}

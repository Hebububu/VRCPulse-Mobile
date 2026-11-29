use dioxus::prelude::*;

use crate::auth::{backend, use_auth, AuthStatus, LoginStep, TwoFactorKind, VerifyError};
use crate::Route;

#[derive(Clone, PartialEq)]
enum Step {
    Credentials,
    TwoFactor { methods: Vec<TwoFactorKind>, active: TwoFactorKind },
}

/// Sign-in screen: restores a saved session at launch, else username + password, then
/// a second factor when VRChat asks for one. Only the session cookies are kept; the
/// password is dropped as soon as the request is sent.
#[component]
pub fn Login() -> Element {
    let nav = use_navigator();
    let auth = use_auth();
    let mut step = use_signal(|| Step::Credentials);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    // Signed in (restored session or just now) → into the app.
    use_effect(move || {
        if matches!(*auth.status.read(), AuthStatus::SignedIn(_)) {
            nav.replace(Route::Friends {});
        }
    });

    let submit_credentials = move |e: FormEvent| {
        e.prevent_default();
        if busy() {
            return;
        }
        let user = username.read().trim().to_string();
        if user.is_empty() || password.read().is_empty() {
            error.set(Some("Enter your VRChat username and password.".into()));
            return;
        }
        // Take the password out of the form state right away.
        let pw = std::mem::take(&mut *password.write());
        error.set(None);
        busy.set(true);
        spawn(async move {
            match backend::login(user, pw).await {
                Ok(LoginStep::SignedIn { profile, persisted }) => auth.signed_in(profile, persisted),
                Ok(LoginStep::NeedsTwoFactor(methods)) => {
                    let active = methods.first().copied().unwrap_or(TwoFactorKind::Totp);
                    code.set(String::new());
                    step.set(Step::TwoFactor { methods, active });
                }
                Err(msg) => error.set(Some(msg)),
            }
            busy.set(false);
        });
    };

    let submit_code = move |e: FormEvent| {
        e.prevent_default();
        let Step::TwoFactor { active, .. } = step() else { return };
        if busy() {
            return;
        }
        let entered = code.read().trim().to_string();
        if !active.is_valid(&entered) {
            error.set(Some(active.invalid_message().into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match backend::verify(active, entered).await {
                Ok((profile, persisted)) => auth.signed_in(profile, persisted),
                // Keep the code: a retry after a failure past the code check doesn't
                // resend it, and a mistyped code is easier to fix than to retype.
                Err(VerifyError::Retry(msg)) => error.set(Some(msg)),
                Err(VerifyError::Restart(msg)) => {
                    code.set(String::new());
                    step.set(Step::Credentials);
                    error.set(Some(msg));
                }
            }
            busy.set(false);
        });
    };

    let status = auth.status.read().clone();
    let notice = match &status {
        AuthStatus::Checking | AuthStatus::SignedIn(_) => {
            return rsx! {
                div { class: "login",
                    Brand {}
                    p { class: "hint", role: "status", "Signing you in…" }
                }
            };
        }
        AuthStatus::SignedOut { notice } => notice.clone(),
    };

    rsx! {
        div { class: "login",
            Brand {}

            match step() {
                Step::Credentials => rsx! {
                    form { class: "fields", onsubmit: submit_credentials,
                        if let Some(msg) = notice {
                            div { class: "notice", role: "status",
                                p { "{msg}" }
                                button {
                                    class: "link-btn",
                                    r#type: "button",
                                    // A restore during a sign-in would swap the cookies under it.
                                    disabled: busy(),
                                    onclick: move |_| auth.resume(),
                                    "Try again"
                                }
                            }
                        }
                        label { class: "field", span { "Username or email" }
                            input {
                                r#type: "text",
                                autocomplete: "username",
                                autocapitalize: "none",
                                spellcheck: "false",
                                disabled: busy(),
                                value: "{username}",
                                oninput: move |e| username.set(e.value()),
                            }
                        }
                        label { class: "field", span { "Password" }
                            input {
                                r#type: "password",
                                autocomplete: "current-password",
                                disabled: busy(),
                                value: "{password}",
                                oninput: move |e| password.set(e.value()),
                            }
                        }
                        if let Some(msg) = error() {
                            p { class: "error", role: "alert", "{msg}" }
                        }
                        button { class: "btn primary block", r#type: "submit", disabled: busy(),
                            if busy() { "Signing in…" } else { "Sign in" }
                        }
                        p { class: "hint", "Your password is only used to sign in. VRCPulse keeps the session, never the password." }
                    }
                },
                Step::TwoFactor { methods, active } => rsx! {
                    form { class: "fields", onsubmit: submit_code,
                        p { class: "lead",
                            "{active.prompt()} "
                            if active != TwoFactorKind::EmailOtp {
                                strong { "{username}" }
                            }
                        }
                        label { class: "field", span { "{active.field_label()}" }
                            input {
                                r#type: "text",
                                inputmode: if active == TwoFactorKind::Recovery { "text" } else { "numeric" },
                                maxlength: if active == TwoFactorKind::Recovery { "9" } else { "6" },
                                autocomplete: "one-time-code",
                                autocapitalize: "none",
                                disabled: busy(),
                                value: "{code}",
                                oninput: move |e| code.set(e.value()),
                            }
                        }
                        if let Some(msg) = error() {
                            p { class: "error", role: "alert", "{msg}" }
                        }
                        button { class: "btn primary block", r#type: "submit", disabled: busy(),
                            if busy() { "Verifying…" } else { "Verify" }
                        }
                        for other in methods.iter().copied().filter(|m| *m != active) {
                            button {
                                key: "{other.switch_label()}",
                                class: "link-btn",
                                r#type: "button",
                                disabled: busy(),
                                onclick: {
                                    let methods = methods.clone();
                                    move |_| {
                                        error.set(None);
                                        code.set(String::new());
                                        step.set(Step::TwoFactor { methods: methods.clone(), active: other });
                                    }
                                },
                                "{other.switch_label()}"
                            }
                        }
                        button {
                            class: "btn ghost block",
                            r#type: "button",
                            disabled: busy(),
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

#[component]
fn Brand() -> Element {
    rsx! {
        div { class: "brand",
            div { class: "brand-mark", "VP" }
            h1 { "VRCPulse" }
            p { class: "lead", "Your VRChat friends, in your pocket." }
        }
    }
}

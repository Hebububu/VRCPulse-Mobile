use dioxus::prelude::*;

use crate::auth::use_auth;
use crate::components::ConfirmSheet;

/// "Sign out" row plus its confirmation sheet, shared by Me and Settings. The sign-out
/// itself runs on the app root (`Auth::sign_out`), so leaving the screen mid-way can't
/// cancel it; the tab shell sends the user to Login when it finishes.
#[component]
pub fn SignOutRow() -> Element {
    let auth = use_auth();
    let mut open = use_signal(|| false);
    let busy = (auth.signing_out)();
    let two_factor = auth.status.read().profile().is_some_and(|p| p.two_factor_enabled);

    rsx! {
        button {
            class: "row action danger",
            disabled: busy,
            onclick: move |_| open.set(true),
            span { class: "row-main", if busy { "Signing out…" } else { "Sign out" } }
        }
        ConfirmSheet {
            open,
            title: "Sign out?",
            message: if two_factor {
                "You'll need your password and two-factor code to sign in again. Alerts stop until you do."
            } else {
                "You'll need your password to sign in again. Alerts stop until you do."
            },
            confirm_label: "Sign out",
            danger: true,
            onconfirm: move |_| auth.sign_out(),
        }
    }
}

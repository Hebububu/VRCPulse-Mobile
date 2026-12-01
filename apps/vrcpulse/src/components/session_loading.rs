use dioxus::prelude::*;

use crate::i18n::tr;

pub(crate) const LOGO: Asset = asset!("/assets/logo.png");

#[component]
pub fn SessionLoading() -> Element {
    rsx! {
        main { class: "session-loading",
            img { class: "brand-mark", src: LOGO, alt: "" }
            h1 { "VRCPulse" }
            p { class: "session-loading-status", role: "status",
                span { class: "spinner", "aria-hidden": "true" }
                {tr!("login-signing-you-in")}
            }
        }
    }
}

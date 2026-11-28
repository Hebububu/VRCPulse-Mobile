use dioxus::prelude::*;

use crate::components::{TagChips, Thumb};

/// Top of an avatar, world, or group page: optional banner, a large square image,
/// title, one meta line, and badges. Users keep the round `Avatar` head instead.
#[component]
pub fn EntityHeader(
    title: String,
    initials: String,
    #[props(default)] subtitle: String,
    #[props(default)] badges: Vec<String>,
    #[props(default)] banner: bool,
) -> Element {
    rsx! {
        if banner {
            div { class: "banner", "aria-hidden": "true" }
        }
        div { class: if banner { "profile-head with-banner" } else { "profile-head" },
            Thumb { label: initials, class: "xl".to_string() }
            h1 { "{title}" }
            if !subtitle.is_empty() {
                p { class: "profile-meta", "{subtitle}" }
            }
            TagChips { tags: badges }
        }
    }
}

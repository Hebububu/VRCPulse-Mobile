use dioxus::prelude::*;

use crate::mock::Status;

/// Neutral round avatar with initials and a status dot. Trust rank is shown as text
/// on the profile instead of a colored ring, to keep lists calm.
#[component]
pub fn Avatar(initials: String, status: Status, #[props(default = false)] large: bool) -> Element {
    let size = if large { "avatar avatar-lg" } else { "avatar" };
    rsx! {
        div { class: "{size}",
            span { "{initials}" }
            div { class: "status-dot {status.class()}" }
        }
    }
}

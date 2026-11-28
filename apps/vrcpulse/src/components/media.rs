use dioxus::prelude::*;

use crate::components::{Icon, IconName};

/// Placeholder image: a neutral tile with initials. Swapped for real thumbnails once
/// images load from VRChat. `class` adds size/shape variants: `lg`, `xl`, `round`.
#[component]
pub fn Thumb(label: String, #[props(default)] class: String) -> Element {
    rsx! {
        div { class: "thumb {class}", "aria-hidden": "true", span { "{label}" } }
    }
}

/// One selectable image in a `div.media-grid` (gallery pickers, avatar grid).
#[component]
pub fn MediaTile(
    label: String,
    caption: String,
    #[props(default)] sub: String,
    #[props(default)] selected: bool,
    #[props(default)] wide: bool,
    onselect: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: if selected { "media-tile selected" } else { "media-tile" },
            "aria-pressed": "{selected}",
            onclick: move |_| onselect.call(()),
            div { class: if wide { "media-img wide" } else { "media-img" },
                span { "{label}" }
                if selected {
                    span { class: "media-check", Icon { name: IconName::Check, size: 14 } }
                }
            }
            span { class: "media-caption", "{caption}" }
            if !sub.is_empty() {
                span { class: "media-sub", "{sub}" }
            }
        }
    }
}

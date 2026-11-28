use dioxus::prelude::*;

use crate::components::{Icon, IconName, Thumb};
use crate::Route;

/// A group, world, or avatar in a list: square thumbnail, title, subtitle, meta.
#[component]
pub fn EntityRow(
    to: Route,
    title: String,
    initials: String,
    #[props(default)] subtitle: String,
    #[props(default)] meta: String,
) -> Element {
    rsx! {
        Link { class: "row", to,
            Thumb { label: initials }
            div { class: "row-main",
                div { class: "row-title", "{title}" }
                if !subtitle.is_empty() {
                    div { class: "row-sub", "{subtitle}" }
                }
            }
            if !meta.is_empty() {
                span { class: "row-meta", "{meta}" }
            }
        }
    }
}

/// A row that opens another page, with a caret on the right.
#[component]
pub fn NavRow(to: Route, label: String, #[props(default)] sub: String, #[props(default)] meta: String) -> Element {
    rsx! {
        Link { class: "row", to,
            div { class: "row-main",
                div { class: "row-title", "{label}" }
                if !sub.is_empty() {
                    div { class: "row-sub", "{sub}" }
                }
            }
            if !meta.is_empty() {
                span { class: "row-meta", "{meta}" }
            }
            Icon { name: IconName::CaretRight, size: 16, class: "row-icon" }
        }
    }
}

/// A label and its value on one line. With `to`, the row links somewhere.
#[component]
pub fn KeyValue(label: String, value: String, to: Option<Route>) -> Element {
    match to {
        Some(to) => rsx! {
            Link { class: "row kv", to,
                span { class: "kv-label", "{label}" }
                span { class: "kv-value link", "{value}" }
                Icon { name: IconName::CaretRight, size: 16, class: "row-icon" }
            }
        },
        None => rsx! {
            div { class: "row kv static",
                span { class: "kv-label", "{label}" }
                span { class: "kv-value", "{value}" }
            }
        },
    }
}

/// A row with a label, optional hint, and an on/off switch.
#[component]
pub fn ToggleRow(label: String, #[props(default)] hint: String, value: Signal<bool>) -> Element {
    let mut value = value;
    let on = value();
    rsx! {
        button {
            class: "row toggle",
            role: "switch",
            "aria-checked": "{on}",
            onclick: move |_| value.toggle(),
            div { class: "row-main",
                div { class: "row-title", "{label}" }
                if !hint.is_empty() {
                    div { class: "row-sub wrap", "{hint}" }
                }
            }
            span { class: if on { "switch on" } else { "switch" }, span { class: "knob" } }
        }
    }
}

/// A row with a check box, for picking several items (friends to invite).
#[component]
pub fn CheckRow(label: String, #[props(default)] sub: String, checked: bool, ontoggle: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "row choice",
            role: "checkbox",
            "aria-checked": "{checked}",
            onclick: move |_| ontoggle.call(()),
            span { class: if checked { "checkbox on" } else { "checkbox" },
                if checked {
                    Icon { name: IconName::Check, size: 14 }
                }
            }
            div { class: "row-main",
                div { class: "row-title", "{label}" }
                if !sub.is_empty() {
                    div { class: "row-sub", "{sub}" }
                }
            }
        }
    }
}

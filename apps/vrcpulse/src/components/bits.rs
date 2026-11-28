use dioxus::prelude::*;

use crate::components::{Icon, IconName};

/// Small neutral labels (tags, platforms, badges).
#[component]
pub fn TagChips(tags: Vec<String>) -> Element {
    if tags.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "chips",
            for t in tags {
                span { key: "{t}", class: "chip", "{t}" }
            }
        }
    }
}

/// Shown in place of a list that has nothing in it.
#[component]
pub fn EmptyState(text: String, #[props(default)] hint: String) -> Element {
    rsx! {
        div { class: "empty",
            p { "{text}" }
            if !hint.is_empty() {
                p { class: "hint", "{hint}" }
            }
        }
    }
}

/// Search field bound to a string signal.
#[component]
pub fn SearchBar(value: Signal<String>, placeholder: String) -> Element {
    let mut value = value;
    rsx! {
        label { class: "search",
            Icon { name: IconName::MagnifyingGlass, size: 18 }
            input {
                r#type: "search",
                placeholder: "{placeholder}",
                "aria-label": "{placeholder}",
                value: "{value}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

/// A short message near the bottom of the screen. Tap to dismiss.
#[component]
pub fn Toast(msg: Signal<Option<String>>) -> Element {
    let mut msg = msg;
    let Some(text) = msg() else {
        return rsx! {};
    };
    rsx! {
        div { class: "toast", role: "status", onclick: move |_| msg.set(None), "{text}" }
    }
}

/// Weekday × hour grid of how often someone is online (levels 0–4).
#[component]
pub fn Heatmap(grid: Vec<[u8; 24]>) -> Element {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    rsx! {
        div { class: "heatmap", role: "img", "aria-label": "Online activity by weekday and hour",
            for (d, row) in grid.into_iter().enumerate() {
                div { key: "{d}", class: "heatmap-row",
                    span { class: "heatmap-day", "{DAYS[d % 7]}" }
                    for (h, level) in row.into_iter().enumerate() {
                        span { key: "{h}", class: "heatmap-cell l{level}" }
                    }
                }
            }
            div { class: "heatmap-row axis",
                span { class: "heatmap-day" }
                span { class: "heatmap-tick", "0" }
                span { class: "heatmap-tick", "6" }
                span { class: "heatmap-tick", "12" }
                span { class: "heatmap-tick", "18" }
            }
        }
    }
}

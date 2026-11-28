use dioxus::prelude::*;

/// A titled group: a small label, an optional right-side note, then its rows.
#[component]
pub fn Section(title: String, #[props(default)] note: String, children: Element) -> Element {
    rsx! {
        section { class: "section",
            div { class: "section-head",
                span { class: "section-title", "{title}" }
                if !note.is_empty() {
                    span { class: "section-note", "{note}" }
                }
            }
            div { class: "list", {children} }
        }
    }
}

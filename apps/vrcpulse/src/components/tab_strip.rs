use dioxus::prelude::*;

/// A row of tabs. Scrolls sideways when the labels don't fit; with `fill` the tabs
/// share the width equally (use that for 2–4 short filters).
#[component]
pub fn TabStrip(items: Vec<&'static str>, active: Signal<usize>, #[props(default)] fill: bool) -> Element {
    let mut active = active;
    rsx! {
        div { class: if fill { "tabstrip fill" } else { "tabstrip" }, role: "tablist",
            for (i, label) in items.into_iter().enumerate() {
                button {
                    key: "{i}",
                    class: if active() == i { "tabstrip-item active" } else { "tabstrip-item" },
                    role: "tab",
                    "aria-selected": "{active() == i}",
                    onclick: move |_| active.set(i),
                    "{label}"
                }
            }
        }
    }
}

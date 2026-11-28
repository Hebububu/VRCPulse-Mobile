use dioxus::prelude::*;

use crate::components::{Icon, IconName};

/// One option in a single-choice list; the selected row shows a check mark.
/// `leading` is optional content before the label (a status dot or an icon).
#[component]
pub fn ChoiceRow(
    label: String,
    selected: bool,
    onselect: EventHandler<()>,
    leading: Option<Element>,
) -> Element {
    rsx! {
        button {
            class: if selected { "row choice selected" } else { "row choice" },
            role: "radio",
            "aria-checked": "{selected}",
            onclick: move |_| onselect.call(()),
            if let Some(leading) = leading {
                {leading}
            }
            span { class: "row-main row-title", "{label}" }
            if selected {
                span { class: "check", Icon { name: IconName::Check, size: 18 } }
            }
        }
    }
}

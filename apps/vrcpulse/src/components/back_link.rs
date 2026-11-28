use dioxus::prelude::*;

use crate::components::{Icon, IconName};
use crate::Route;

/// Back button for pages that can be opened from several places (a user page can be
/// reached from Friends, Search, a group, or the inbox). Goes back in history when
/// there is history, otherwise to `fallback`.
#[component]
pub fn BackLink(label: String, fallback: Route) -> Element {
    let nav = use_navigator();
    rsx! {
        button {
            class: "back",
            onclick: move |_| {
                if nav.can_go_back() {
                    nav.go_back();
                } else {
                    nav.push(fallback.clone());
                }
            },
            Icon { name: IconName::CaretLeft, size: 18 }
            "{label}"
        }
    }
}

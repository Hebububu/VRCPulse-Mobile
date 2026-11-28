use dioxus::prelude::*;

use crate::components::{Icon, IconName};
use crate::mock::{self, FeedEntry, FeedKind};

/// Friend activity log, newest first. Gap rows mark time the app wasn't collecting.
#[component]
pub fn Feed() -> Element {
    rsx! {
        header { class: "page-header", h1 { "Feed" } }
        div { class: "list",
            for (i, e) in mock::feed().into_iter().enumerate() {
                if e.kind == FeedKind::Gap {
                    div { key: "{i}", class: "gap", role: "note",
                        span { class: "gap-line" }
                        span { class: "gap-text", "Not collected · {e.time}" }
                        span { class: "gap-line" }
                    }
                } else {
                    FeedRow { key: "{i}", entry: e }
                }
            }
        }
    }
}

#[component]
fn FeedRow(entry: FeedEntry) -> Element {
    let icon = match entry.kind {
        FeedKind::Online => IconName::SignIn,
        FeedKind::Offline => IconName::SignOut,
        FeedKind::Location => IconName::MapPin,
        FeedKind::Status | FeedKind::Gap => IconName::ChatCircleText,
    };
    rsx! {
        div { class: "row static",
            Icon { name: icon, size: 20, class: "row-icon" }
            div { class: "row-main",
                div {
                    span { class: "row-title", "{entry.friend}" }
                    " {entry.detail}"
                }
            }
            span {
                class: "row-meta time",
                title: if entry.approximate { "Found after reconnecting; exact time unknown" } else { "" },
                if entry.approximate { "≈ {entry.time}" } else { "{entry.time}" }
            }
        }
    }
}

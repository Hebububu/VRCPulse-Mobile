use dioxus::prelude::*;

use crate::components::{FriendRow, Icon, IconName, Section};
use crate::mock::{self, Friend, Place};
use crate::Route;

/// Friends list: online friends grouped by shared instance, then the rest.
#[component]
pub fn Friends() -> Element {
    let mut query = use_signal(String::new);

    let q = query.read().trim().to_lowercase();
    let all: Vec<Friend> = mock::friends()
        .into_iter()
        .filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q))
        .collect();

    // Group friends in visible instances by instance key, keeping first-seen order.
    let mut instances: Vec<(&'static str, String, Vec<Friend>)> = Vec::new();
    let mut elsewhere = Vec::new();
    let mut website = Vec::new();
    let mut offline = Vec::new();
    for f in all.iter().cloned() {
        match &f.place {
            Place::Instance { key, .. } => match instances.iter_mut().find(|(k, _, _)| k == key) {
                Some((_, _, list)) => list.push(f),
                None => instances.push((key, f.place.label(), vec![f])),
            },
            Place::Private | Place::Traveling => elsewhere.push(f),
            Place::Website => website.push(f),
            Place::Offline => offline.push(f),
        }
    }
    let online_count = all.iter().filter(|f| !matches!(f.place, Place::Offline)).count();

    rsx! {
        header { class: "page-header",
            h1 { "Friends" }
            div { class: "header-tools",
                span { class: "page-note", "{online_count} online" }
                Link { class: "icon-btn", to: Route::Search {}, "aria-label": "Search VRChat",
                    Icon { name: IconName::MagnifyingGlass, size: 20 }
                }
            }
        }
        label { class: "search",
            Icon { name: IconName::MagnifyingGlass, size: 18 }
            input {
                r#type: "search",
                placeholder: "Search friends",
                "aria-label": "Search friends",
                value: "{query}",
                oninput: move |e| query.set(e.value()),
            }
        }

        for (key, title, list) in instances {
            Section {
                key: "{key}",
                title,
                note: if list.len() > 1 { format!("{} together", list.len()) } else { String::new() },
                for f in list {
                    FriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if !elsewhere.is_empty() {
            Section { title: "Private or traveling",
                for f in elsewhere {
                    FriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if !website.is_empty() {
            Section { title: "On website",
                for f in website {
                    FriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if !offline.is_empty() {
            Section { title: "Offline",
                for f in offline {
                    FriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if all.is_empty() {
            p { class: "empty", "No friends match “{query}”." }
        }
    }
}

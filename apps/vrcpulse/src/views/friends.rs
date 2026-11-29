use dioxus::prelude::*;

use crate::auth::{use_auth, AppError};
use crate::i18n::{app_error_message, render, tr};
use crate::components::{Icon, IconName, LiveFriendRow, Section};
use crate::friends_state::use_friends;
use crate::live_friends::{LiveFriend, LivePlace};
use crate::Route;

/// Friends list: online friends grouped by shared instance, then the rest. Live data
/// on native builds, mock data in the web demo.
#[component]
pub fn Friends() -> Element {
    let auth = use_auth();
    let store = use_friends();
    let mut query = use_signal(String::new);

    use_hook(move || store.ensure_loaded(auth));

    let loading = (store.loading)();
    let error = (store.error)();
    let truncated = (store.truncated)();
    let Some(list) = (store.list)() else {
        return rsx! {
            FriendsHeader { online_count: None, loading }
            if let Some(msg) = error {
                ErrorLine { msg }
            } else {
                div { class: "loading-block", role: "status", "aria-label": "Loading friends",
                    span { class: "spinner lg" }
                }
            }
        };
    };

    let q = query.read().trim().to_lowercase();
    let online_count = list.iter().filter(|f| !matches!(f.place, LivePlace::Offline { .. })).count();
    let shown: Vec<LiveFriend> =
        list.iter().filter(|f| q.is_empty() || f.display_name.to_lowercase().contains(&q)).cloned().collect();

    // Group friends in visible instances by instance key, keeping first-seen order.
    let mut instances: Vec<(String, String, Vec<LiveFriend>)> = Vec::new();
    let mut elsewhere = Vec::new();
    let mut website = Vec::new();
    let mut offline = Vec::new();
    for f in shown.iter().cloned() {
        match &f.place {
            LivePlace::Instance { key, .. } => match instances.iter_mut().find(|(k, _, _)| k == key) {
                Some((_, _, group)) => group.push(f),
                None => instances.push((key.clone(), f.place.label(), vec![f])),
            },
            LivePlace::Private | LivePlace::Traveling => elsewhere.push(f),
            LivePlace::Website => website.push(f),
            LivePlace::Offline { .. } => offline.push(f),
        }
    }

    rsx! {
        FriendsHeader { online_count: Some(online_count), loading }
        if let Some(msg) = error {
            ErrorLine { msg }
        }
        if truncated {
            p { class: "notice", "Showing the first {list.len()} online friends." }
        }
        if !list.is_empty() {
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
        }

        for (key, title, group) in instances {
            Section {
                key: "{key}",
                title,
                note: if group.len() > 1 { format!("{} together", group.len()) } else { String::new() },
                for f in group {
                    LiveFriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if !elsewhere.is_empty() {
            Section { title: "Private or traveling",
                for f in elsewhere {
                    LiveFriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if !website.is_empty() {
            Section { title: "On website",
                for f in website {
                    LiveFriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        // Only the demo has offline rows: the live fetch asks for online friends.
        if !offline.is_empty() {
            Section { title: "Offline",
                for f in offline {
                    LiveFriendRow { key: "{f.id}", friend: f }
                }
            }
        }
        if list.is_empty() {
            p { class: "empty", "No friends online right now." }
        } else if shown.is_empty() {
            p { class: "empty", "No friends match “{query}”." }
        }
    }
}

#[component]
fn FriendsHeader(online_count: Option<usize>, loading: bool) -> Element {
    let auth = use_auth();
    let store = use_friends();
    rsx! {
        header { class: "page-header",
            h1 { "Friends" }
            div { class: "header-tools",
                if let Some(n) = online_count {
                    span { class: "page-note", "{n} online" }
                }
                button {
                    class: "icon-btn",
                    "aria-label": "Refresh friends",
                    disabled: loading,
                    onclick: move |_| store.refresh(auth),
                    if loading {
                        span { class: "spinner", role: "status", "aria-label": "Refreshing" }
                    } else {
                        Icon { name: IconName::ArrowClockwise, size: 20 }
                    }
                }
                Link { class: "icon-btn", to: Route::Search {}, "aria-label": "Search VRChat",
                    Icon { name: IconName::MagnifyingGlass, size: 20 }
                }
            }
        }
    }
}

#[component]
fn ErrorLine(msg: AppError) -> Element {
    let auth = use_auth();
    let store = use_friends();
    let loading = (store.loading)();
    rsx! {
        div { class: "notice inline-error", role: "alert",
            span { {format!("{} {}", tr!("friends-load-failed"), render(&app_error_message(&msg)))} }
            button {
                class: "btn small",
                disabled: loading,
                onclick: move |_| store.refresh(auth),
                {tr!("friends-retry")}
            }
        }
    }
}

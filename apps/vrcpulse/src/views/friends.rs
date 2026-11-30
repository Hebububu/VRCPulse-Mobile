use dioxus::prelude::*;

use crate::auth::{use_auth, AppError};
use crate::components::{Icon, IconName, PersonRow, Section};
use crate::i18n::{app_error_message, place_title, render, tr};
use crate::live_friends::group_people;
use crate::people_state::use_people;
use crate::worlds_state::use_worlds;
use crate::Route;

/// Friends list: online friends grouped by shared instance, then the rest. Live data
/// on native builds, mock data in the web demo.
#[component]
pub fn Friends() -> Element {
    let auth = use_auth();
    let store = use_people();
    let worlds = use_worlds();
    let mut query = use_signal(String::new);

    use_hook(move || store.ensure_loaded(auth));

    let loading = (store.loading)();
    let state = store.state.read();
    let error = state.error.clone();
    let Some(order) = state.online.as_ref() else {
        return rsx! {
            FriendsHeader { online_count: None, loading }
            if let Some(msg) = error {
                ErrorLine { msg }
            } else {
                div { class: "loading-block", role: "status", "aria-label": tr!("friends-loading"),
                    span { class: "spinner lg" }
                }
            }
        };
    };

    let total = order.len();
    let g = group_people(&state.people, order, &query.read());
    let truncated = state.truncated;
    drop(state);

    rsx! {
        FriendsHeader { online_count: Some(g.online_count), loading }
        if let Some(msg) = error {
            ErrorLine { msg }
        }
        if truncated {
            p { class: "notice", {tr!("friends-truncated", n: total)} }
        }
        if total > 0 {
            label { class: "search",
                Icon { name: IconName::MagnifyingGlass, size: 18 }
                input {
                    r#type: "search",
                    placeholder: tr!("friends-search"),
                    "aria-label": tr!("friends-search"),
                    value: "{query}",
                    oninput: move |e| query.set(e.value()),
                }
            }
        }

        for group in g.instances {
            Section {
                key: "{group.key}",
                title: place_title(&group.place, group.place.world_id().and_then(|w| worlds.get(w)).as_ref()),
                note: if group.members.len() > 1 { tr!("friends-together", n: group.members.len()) } else { String::new() },
                for p in group.members {
                    PersonRow { key: "{p.id}", person: p }
                }
            }
        }
        if !g.elsewhere.is_empty() {
            Section { title: tr!("friends-section-elsewhere"),
                for p in g.elsewhere {
                    PersonRow { key: "{p.id}", person: p }
                }
            }
        }
        if !g.website.is_empty() {
            Section { title: tr!("friends-section-website"),
                for p in g.website {
                    PersonRow { key: "{p.id}", person: p }
                }
            }
        }
        // Only the demo has offline rows: the live fetch asks for online friends.
        if !g.offline.is_empty() {
            Section { title: tr!("friends-section-offline"),
                for p in g.offline {
                    PersonRow { key: "{p.id}", person: p }
                }
            }
        }
        if total == 0 {
            p { class: "empty", {tr!("friends-empty")} }
        } else if g.shown == 0 {
            p { class: "empty", {tr!("friends-no-match", query: query.read().clone())} }
        }
    }
}

#[component]
fn FriendsHeader(online_count: Option<usize>, loading: bool) -> Element {
    let auth = use_auth();
    let store = use_people();
    rsx! {
        header { class: "page-header",
            h1 { {tr!("friends-title")} }
            div { class: "header-tools",
                if let Some(n) = online_count {
                    span { class: "page-note", {tr!("friends-online-count", n: n)} }
                }
                button {
                    class: "icon-btn",
                    "aria-label": tr!("friends-refresh"),
                    disabled: loading,
                    onclick: move |_| store.refresh(auth, true),
                    if loading {
                        span { class: "spinner", role: "status", "aria-label": tr!("friends-refreshing") }
                    } else {
                        Icon { name: IconName::ArrowClockwise, size: 20 }
                    }
                }
                Link { class: "icon-btn", to: Route::Search {}, "aria-label": tr!("friends-search-vrchat"),
                    Icon { name: IconName::MagnifyingGlass, size: 20 }
                }
            }
        }
    }
}

#[component]
fn ErrorLine(msg: AppError) -> Element {
    let auth = use_auth();
    let store = use_people();
    let loading = (store.loading)();
    rsx! {
        div { class: "notice inline-error", role: "alert",
            span { {format!("{} {}", tr!("friends-load-failed"), render(&app_error_message(&msg)))} }
            button {
                class: "btn small",
                disabled: loading,
                onclick: move |_| store.refresh(auth, true),
                {tr!("friends-retry")}
            }
        }
    }
}

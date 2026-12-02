use dioxus::prelude::*;

use crate::components::{BackLink, EmptyState, EntityRow, FriendRow, SearchBar, TabStrip};
use crate::mock;
use crate::Route;

/// Search VRChat for users, worlds, avatars, and groups. Reached from the Friends tab.
#[component]
pub fn Search() -> Element {
    let query = use_signal(String::new);
    let kind = use_signal(|| 0usize);
    let q = query.read().trim().to_lowercase();

    rsx! {
        BackLink { label: "Friends", fallback: Route::Friends {} }
        header { class: "page-header", h1 { "Search" } }
        SearchBar { value: query, placeholder: "Search VRChat" }
        TabStrip { items: vec![crate::i18n::tr!("tab-users"), crate::i18n::tr!("tab-worlds"), crate::i18n::tr!("tab-avatars"), crate::i18n::tr!("tab-groups")], active: kind, fill: true }

        if q.is_empty() {
            EmptyState {
                text: match kind() {
                    0 => "Find people by display name.",
                    1 => "Find worlds by name or tag.",
                    2 => "Find avatars by name or tag.",
                    _ => "Find groups by name or code, like LNTRN.4021.",
                },
                hint: if kind() == 2 { "VRChat has no avatar search. VRCPulse uses the search provider set in Settings." } else { "" },
            }
        } else {
            {match kind() {
                0 => {
                    let users: Vec<_> = mock::friends().into_iter().chain(mock::others())
                        .filter(|u| u.name.to_lowercase().contains(&q))
                        .collect();
                    rsx! {
                        if users.is_empty() { EmptyState { text: "No users found." } }
                        div { class: "list",
                            for u in users { FriendRow { key: "{u.id}", friend: u } }
                        }
                    }
                }
                1 => {
                    let worlds: Vec<_> = mock::worlds().into_iter()
                        .filter(|w| w.published || w.mine)
                        .filter(|w| w.name.to_lowercase().contains(&q) || w.tags.iter().any(|t| t.contains(&q)))
                        .collect();
                    rsx! {
                        if worlds.is_empty() { EmptyState { text: "No worlds found." } }
                        div { class: "list",
                            for w in worlds {
                                EntityRow {
                                    key: "{w.id}",
                                    to: Route::WorldDetail { id: w.id.to_string() },
                                    title: w.name,
                                    initials: w.initials(),
                                    subtitle: "by {w.author} · {w.visits} visits",
                                }
                            }
                        }
                    }
                }
                2 => {
                    let avatars: Vec<_> = mock::avatars().into_iter()
                        .filter(|a| a.public || a.mine)
                        .filter(|a| a.name.to_lowercase().contains(&q) || a.tags.iter().any(|t| t.contains(&q)))
                        .collect();
                    rsx! {
                        if avatars.is_empty() { EmptyState { text: "No avatars found." } }
                        div { class: "list",
                            for a in avatars {
                                EntityRow {
                                    key: "{a.id}",
                                    to: Route::AvatarDetail { id: a.id.to_string() },
                                    title: a.name,
                                    initials: a.initials(),
                                    subtitle: "by {a.author} · {a.platforms.join(\" · \")}",
                                }
                            }
                        }
                    }
                }
                _ => {
                    let groups: Vec<_> = mock::groups().into_iter()
                        .filter(|g| g.membership != mock::Membership::Blocked)
                        .filter(|g| g.name.to_lowercase().contains(&q) || g.short_code.to_lowercase().contains(&q))
                        .collect();
                    rsx! {
                        if groups.is_empty() { EmptyState { text: "No groups found." } }
                        div { class: "list",
                            for g in groups {
                                EntityRow {
                                    key: "{g.id}",
                                    to: Route::GroupDetail { id: g.id.to_string() },
                                    title: g.name,
                                    initials: g.initials(),
                                    subtitle: "{g.short_code} · {g.members} members",
                                }
                            }
                        }
                    }
                }
            }}
        }
    }
}

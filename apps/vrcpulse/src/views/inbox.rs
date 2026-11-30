use dioxus::prelude::*;

use crate::components::{RemoteImage, EmptyState, InviteSheet, TabStrip, Thumb, Toast};
use crate::mock::{self, NotifKind, Notification, Status};
use crate::Route;

/// The Alerts tab: notifications that arrived (friend requests, invites, boops, group
/// news), with inline replies. Alert rules live one level down.
#[component]
pub fn Inbox() -> Element {
    let mut items = use_signal(mock::notifications);
    let filter = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let mut reply_open = use_signal(|| false);
    let mut reply_to = use_signal(|| None::<Notification>);

    let unread = items.read().iter().filter(|n| n.unread).count();
    let shown: Vec<Notification> = items()
        .into_iter()
        .filter(|n| match filter() {
            1 => !n.kind.is_group(),
            2 => n.kind.is_group(),
            _ => true,
        })
        .collect();

    // Removes a handled notification and confirms what happened.
    let mut resolve = move |id: &'static str, msg: String| {
        items.write().retain(|n| n.id != id);
        toast.set(Some(format!("{msg} (not connected yet)")));
    };

    rsx! {
        header { class: "page-header",
            h1 { "Alerts" }
            Link { class: "link-btn", to: Route::AlertRules {}, "Rules" }
        }

        TabStrip { items: vec!["All", "Friends", "Groups"], active: filter, fill: true }

        if unread > 0 {
            div { class: "list-tools",
                span { class: "hint", "{unread} unread" }
                button {
                    class: "link-btn",
                    onclick: move |_| items.write().iter_mut().for_each(|n| n.unread = false),
                    "Mark all read"
                }
            }
        }

        if shown.is_empty() {
            EmptyState { text: "Nothing here.", hint: "Friend requests, invites, and group news show up here." }
        }

        div { class: "list",
            for n in shown {
                div { key: "{n.id}", class: if n.unread { "row notif unread" } else { "row notif" },
                    Link {
                        class: "notif-main",
                        to: if n.kind.is_group() { Route::GroupDetail { id: n.from_id.to_string() } } else { Route::UserDetail { id: n.from_id.to_string() } },
                        if n.kind.is_group() {
                            Thumb { label: n.from.chars().take(2).collect::<String>().to_uppercase() }
                        } else {
                            RemoteImage {
                                initials: n.from.chars().take(2).collect::<String>().to_uppercase(),
                                status: mock::user(n.from_id).map(|u| u.status).unwrap_or(Status::Offline),
                            }
                        }
                        div { class: "row-main",
                            div { class: "row-sub", "{n.kind.label()} · {n.time}" }
                            div { class: "row-title", "{n.from}" }
                            div { class: "row-sub wrap", "{n.detail}" }
                        }
                    }
                    {match n.kind {
                        NotifKind::FriendRequest | NotifKind::GroupInvite => rsx! {
                            div { class: "notif-actions",
                                button { class: "btn small primary", onclick: move |_| resolve(n.id, format!("Accepted {}", n.from)), "Accept" }
                                button { class: "btn small", onclick: move |_| resolve(n.id, "Declined".into()), "Decline" }
                            }
                        },
                        NotifKind::Invite => rsx! {
                            div { class: "notif-actions",
                                button { class: "btn small primary", onclick: move |_| resolve(n.id, format!("Joining {}", n.detail)), "Join" }
                                button {
                                    class: "btn small",
                                    onclick: {
                                        let n = n.clone();
                                        move |_| { reply_to.set(Some(n.clone())); reply_open.set(true); }
                                    },
                                    "Reply"
                                }
                            }
                        },
                        NotifKind::RequestInvite => rsx! {
                            div { class: "notif-actions",
                                button { class: "btn small primary", onclick: move |_| resolve(n.id, format!("Invited {}", n.from)), "Invite" }
                                button {
                                    class: "btn small",
                                    onclick: {
                                        let n = n.clone();
                                        move |_| { reply_to.set(Some(n.clone())); reply_open.set(true); }
                                    },
                                    "Reply"
                                }
                            }
                        },
                        _ => rsx! {
                            button { class: "link-btn", "aria-label": "Dismiss", onclick: move |_| resolve(n.id, "Dismissed".into()), "Dismiss" }
                        },
                    }}
                }
            }
        }

        InviteSheet {
            open: reply_open,
            title: format!("Reply to {}", reply_to().map(|n| n.from).unwrap_or("")),
            action_label: "Send reply",
            onsend: move |msg: String| {
                if let Some(n) = reply_to() {
                    let text = if msg.is_empty() { "Declined".to_string() } else { format!("Replied \"{msg}\"") };
                    resolve(n.id, text);
                }
            },
        }
        Toast { msg: toast }
    }
}

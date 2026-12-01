use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::auth::{use_auth, AuthStatus};
use crate::components::{Icon, IconName, SessionLoading};
use crate::i18n::{notice_message, render_all};
use crate::mock;
use crate::Route;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Friends,
    Feed,
    Alerts,
    Me,
}

/// The tab a route belongs to. Avatar, world, and group pages can be opened from any
/// tab, so they return `None` and the previous tab stays highlighted.
fn tab_for(route: &Route) -> Option<Tab> {
    match route {
        Route::Friends {} | Route::UserDetail { .. } | Route::Search {} => Some(Tab::Friends),
        Route::Feed {} => Some(Tab::Feed),
        Route::Inbox {} | Route::AlertRules {} => Some(Tab::Alerts),
        Route::Me {}
        | Route::EditProfile {}
        | Route::ProfileMedia {}
        | Route::MyAvatars {}
        | Route::MyWorlds {}
        | Route::MyGroups {}
        | Route::Favorites {}
        | Route::Moderation {}
        | Route::Settings {} => Some(Tab::Me),
        _ => None,
    }
}

/// App shell for signed-in screens: scrolling content plus a bottom tab bar.
/// Signed-out visitors (including deep links) are sent to the login screen. While the
/// saved session is still being restored the shell shows a loader and keeps the
/// route, so a deep link opened at launch lands where it pointed.
#[component]
pub fn TabLayout() -> Element {
    let nav = use_navigator();
    let auth = use_auth();
    use_effect(move || {
        if matches!(*auth.status.read(), AuthStatus::SignedOut { .. }) {
            nav.replace(Route::Login {});
        }
    });

    let route = use_route::<Route>();
    // Plain cell, not a signal: remembering the last tab must not trigger a re-render.
    let last = use_hook(|| Rc::new(Cell::new(Tab::Friends)));
    let active = tab_for(&route).unwrap_or(last.get());
    last.set(active);

    match &*auth.status.read() {
        AuthStatus::Checking => return rsx! { SessionLoading {} },
        AuthStatus::SignedOut { .. } => return rsx! {},
        AuthStatus::SignedIn(_) => {}
    }

    let unread = mock::notifications().iter().filter(|n| n.unread).count();
    let tabs = [
        (Tab::Friends, Route::Friends {}, IconName::Users, "Friends"),
        (Tab::Feed, Route::Feed {}, IconName::ClockCounterClockwise, "Feed"),
        (Tab::Alerts, Route::Inbox {}, IconName::Bell, "Alerts"),
        (Tab::Me, Route::Me {}, IconName::UserCircle, "Me"),
    ];

    rsx! {
        div { class: "shell",
            main { class: "content", Outlet::<Route> {} }
            if let Some(n) = (auth.notice)() {
                // Same look as Toast; the notice is translated here, when it's drawn.
                div {
                    class: "toast",
                    role: "status",
                    onclick: move |_| {
                        let mut notice = auth.notice;
                        notice.set(None);
                    },
                    {render_all(&notice_message(&n))}
                }
            }
            nav { class: "tabbar",
                for (tab, to, icon, label) in tabs {
                    Link {
                        class: if tab == active { "tab active" } else { "tab" },
                        to,
                        span { class: "tab-icon",
                            Icon { name: icon, size: 22 }
                            if tab == Tab::Alerts && unread > 0 {
                                span { class: "badge", "aria-label": "{unread} unread", "{unread}" }
                            }
                        }
                        span { "{label}" }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;

use crate::components::{Avatar, ChoiceRow, NavRow, Section};
use crate::me_state::use_me;
use crate::mock::{self, Membership, Status};
use crate::Route;

/// Your own page: quick status, then links to everything you manage.
#[component]
pub fn Me() -> Element {
    let nav = use_navigator();
    let mut me = use_me();
    let state = me();

    let avatars = mock::avatars().into_iter().filter(|a| a.mine).count();
    let worlds = mock::worlds().into_iter().filter(|w| w.mine).count();
    let groups = mock::groups()
        .into_iter()
        .filter(|g| matches!(g.membership, Membership::Owner | Membership::Member))
        .count();
    let current = mock::avatar(mock::CURRENT_AVATAR).map(|a| a.name).unwrap_or("—");

    rsx! {
        header { class: "page-header", h1 { "Me" } }

        div { class: "profile-head compact",
            Avatar { initials: "ME".to_string(), status: state.status, large: true }
            p { class: "profile-name", "{state.name}" }
            p { class: "profile-meta",
                "{state.status.label()}"
                if !state.status_desc.is_empty() {
                    " · {state.status_desc}"
                }
            }
            Link { class: "btn", to: Route::EditProfile {}, "Edit profile" }
        }

        Section { title: "Status",
            for s in Status::SELECTABLE {
                ChoiceRow {
                    key: "{s.label()}",
                    label: s.label(),
                    selected: state.status == s,
                    onselect: move |_| me.write().status = s,
                    leading: rsx! { span { class: "status-dot inline {s.class()}" } },
                }
            }
        }

        Section { title: "Profile",
            NavRow { to: Route::EditProfile {}, label: "Status text, bio, and links" }
            NavRow { to: Route::ProfileMedia {}, label: "Profile images", sub: "Icon, banner, background" }
        }

        Section { title: "Your content",
            NavRow { to: Route::MyAvatars {}, label: "Avatars", sub: "Wearing {current}", meta: "{avatars}" }
            NavRow { to: Route::MyWorlds {}, label: "Worlds", meta: "{worlds}" }
            NavRow { to: Route::MyGroups {}, label: "Groups", meta: "{groups}" }
            NavRow { to: Route::Favorites {}, label: "Favorites" }
        }

        Section { title: "Account",
            NavRow { to: Route::Moderation {}, label: "Blocked and muted" }
            NavRow { to: Route::Settings {}, label: "Settings" }
        }

        div { class: "list end",
            button { class: "row action danger", onclick: move |_| { nav.replace(Route::Login {}); },
                span { class: "row-main", "Sign out" }
            }
        }
    }
}

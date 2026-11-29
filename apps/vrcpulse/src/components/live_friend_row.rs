use dioxus::prelude::*;

use crate::components::{Avatar, Icon, IconName};
use crate::live_friends::{LiveFriend, LivePlace};
use crate::Route;

/// One friend in the Friends tab. Demo rows open the profile; live rows don't link
/// until `GET users/{id}` backs the detail screen.
#[component]
pub fn LiveFriendRow(friend: LiveFriend) -> Element {
    let subtitle = match (&friend.place, friend.status_description.as_str()) {
        (LivePlace::Offline { last_seen: Some(seen) }, _) => format!("Last seen {seen}"),
        (_, "") => friend.place.label(),
        (_, desc) => desc.to_string(),
    };
    let body = rsx! {
        Avatar { initials: friend.initials(), status: friend.status }
        div { class: "row-main",
            div { class: "row-title",
                "{friend.display_name}"
                if friend.favorite {
                    span { class: "fav", title: "Favorite", Icon { name: IconName::StarFill, size: 12 } }
                }
            }
            div { class: "row-sub", "{subtitle}" }
        }
        span { class: "row-meta", "{friend.platform}" }
    };
    if friend.linkable {
        rsx! {
            Link { class: "row", to: Route::UserDetail { id: friend.id.clone() }, {body} }
        }
    } else {
        rsx! {
            div { class: "row", {body} }
        }
    }
}

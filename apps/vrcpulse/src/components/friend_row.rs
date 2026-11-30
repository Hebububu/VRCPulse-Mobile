use dioxus::prelude::*;

use crate::components::{RemoteImage, Icon, IconName};
use crate::mock::{Friend, Place};
use crate::Route;

/// One friend in a list. Taps open the friend's profile.
#[component]
pub fn FriendRow(friend: Friend) -> Element {
    let subtitle = match (&friend.place, friend.status_desc) {
        (Place::Offline, _) => format!("Last seen {}", friend.last_seen),
        (_, "") => friend.place.label(),
        (_, desc) => desc.to_string(),
    };
    rsx! {
        Link { class: "row", to: Route::UserDetail { id: friend.id.to_string() },
            RemoteImage { initials: friend.initials(), status: friend.status }
            div { class: "row-main",
                div { class: "row-title",
                    "{friend.name}"
                    if friend.favorite {
                        span { class: "fav", title: "Favorite", Icon { name: IconName::StarFill, size: 12 } }
                    }
                }
                div { class: "row-sub", "{subtitle}" }
            }
            span { class: "row-meta", "{friend.platform}" }
        }
    }
}

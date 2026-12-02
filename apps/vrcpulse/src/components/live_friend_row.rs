use dioxus::prelude::*;

use crate::components::{Icon, IconName, RemoteImage};
use crate::i18n::{now, place_label, render, time_since, tr};
use crate::live_friends::{LivePerson, LivePlace};
use crate::Route;

/// One person in the Friends tab. Every row opens the profile.
#[component]
pub fn PersonRow(person: LivePerson) -> Element {
    let subtitle = match (&person.place, person.status_description.as_str()) {
        (LivePlace::Offline { last_seen: Some(seen) }, _) => tr!("friends-last-seen", when: seen.clone()),
        (LivePlace::Offline { last_seen: None }, _) => {
            match (person.last_activity, person.last_login) {
                (Some(activity), _) => tr!("friends-last-activity", when: render(&time_since(activity, now()))),
                (None, Some(login)) => tr!("friends-last-login", when: render(&time_since(login, now()))),
                (None, None) => tr!("friends-section-offline"),
            }
        }
        (place, "") => place_label(place).map(|m| render(&m)).unwrap_or_default(),
        (_, desc) => desc.to_string(),
    };
    rsx! {
        Link { class: "row", to: Route::UserDetail { id: person.id.clone() },
            RemoteImage { url: person.thumb_url.clone(), initials: person.initials(), status: person.status }
            div { class: "row-main",
                div { class: "row-title",
                    "{person.display_name}"
                    if person.favorite {
                        span { class: "fav", title: tr!("friends-favorite"), Icon { name: IconName::StarFill, size: 12 } }
                    }
                }
                div { class: "row-sub", "{subtitle}" }
            }
            span { class: "row-meta", "{person.platform}" }
        }
    }
}

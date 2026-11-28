use dioxus::prelude::*;

use crate::components::{BackLink, ChoiceRow, Section, ToggleRow};
use crate::Route;

/// Alert rules the user picks: who, which events, and when.
#[component]
pub fn AlertRules() -> Element {
    let mut target = use_signal(|| "Favorites");
    let online = use_signal(|| true);
    let location = use_signal(|| false);
    let same_instance = use_signal(|| true);
    let status = use_signal(|| false);
    let requests = use_signal(|| true);
    let invites = use_signal(|| true);
    let groups = use_signal(|| false);
    let quiet = use_signal(|| true);
    let background = use_signal(|| false);

    rsx! {
        BackLink { label: "Alerts", fallback: Route::Inbox {} }
        header { class: "page-header", h1 { "Alert rules" } }

        Section { title: "Alert me about",
            for t in ["Favorites", "Everyone", "Chosen friends"] {
                ChoiceRow { key: "{t}", label: t, selected: target() == t, onselect: move |_| target.set(t) }
            }
        }

        Section { title: "Events",
            ToggleRow { label: "Comes online", value: online }
            ToggleRow { label: "Changes world", value: location }
            ToggleRow { label: "Friends meet up", hint: "Two of them join the same instance", value: same_instance }
            ToggleRow { label: "Changes status", value: status }
            ToggleRow { label: "Friend requests", value: requests }
            ToggleRow { label: "Invites and invite requests", value: invites }
            ToggleRow { label: "Group posts and events", value: groups }
        }

        Section { title: "Schedule",
            ToggleRow { label: "Quiet hours", hint: "23:00 – 08:00, no sound", value: quiet }
        }

        Section { title: "Background",
            ToggleRow {
                label: "Collect in background",
                hint: "Android keeps running with a notification. iPhone checks when iOS allows, and gaps show in Feed.",
                value: background,
            }
        }
    }
}

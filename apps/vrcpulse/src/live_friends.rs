//! Friends-list view model shared by the live list (native) and the web demo.
//!
//! `mock::Friend` borrows `&'static str` and can't hold API data, so the Friends tab
//! renders this owned type instead. The demo maps its mock friends into it.

use vrc_protocol::{Access, Location};

use crate::mock::{self, Status};

#[derive(Clone, PartialEq, Debug)]
pub enum LivePlace {
    Instance {
        /// Full location string: equal for everyone in the same instance.
        key: String,
        world_id: String,
        /// Known in the demo. Live data leaves it `None` until world lookups exist.
        world_name: Option<String>,
        instance_no: String,
        access: Access,
        region: Option<String>,
    },
    Private,
    Traveling,
    /// Active on the website or companion app, not in VRChat.
    Website,
    /// Demo only: the live fetch asks for online friends.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
    Offline { last_seen: Option<String> },
}

impl LivePlace {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // native only
    pub fn from_location(loc: Location) -> Self {
        match loc {
            Location::Instance(i) => LivePlace::Instance {
                key: i.key,
                world_id: i.world_id,
                world_name: None,
                instance_no: i.instance_no,
                access: i.access,
                region: i.region,
            },
            Location::Private => LivePlace::Private,
            Location::Traveling => LivePlace::Traveling,
            // In the online list, "offline" means signed in on the website/app.
            Location::Offline => LivePlace::Website,
            Location::Unknown(raw) => {
                // Shape only: instance ids identify where someone is.
                dioxus::logger::tracing::warn!("unknown friend location shape ({} chars)", raw.len());
                LivePlace::Private
            }
        }
    }

    /// Section title for an instance, or the row subtitle for everything else.
    pub fn label(&self) -> String {
        match self {
            LivePlace::Instance { world_name, instance_no, access, region, .. } => {
                let mut parts: Vec<String> = Vec::new();
                if let Some(w) = world_name {
                    parts.push(w.clone());
                }
                parts.push(access.label().to_string());
                if let Some(r) = region {
                    parts.push(r.clone());
                }
                if world_name.is_none() {
                    parts.push(format!("#{instance_no}"));
                }
                parts.join(" · ")
            }
            LivePlace::Private => "Private instance".into(),
            LivePlace::Traveling => "Traveling…".into(),
            LivePlace::Website => "On website".into(),
            LivePlace::Offline { .. } => "Offline".into(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct LiveFriend {
    pub id: String,
    pub display_name: String,
    pub status: Status,
    pub status_description: String,
    pub thumb_url: Option<String>,
    /// Short platform label ("PC", "Android", "iOS"), empty when unknown.
    pub platform: String,
    /// Always false for live rows until favorites are fetched.
    pub favorite: bool,
    pub place: LivePlace,
    /// Whether tapping opens a profile. Live rows don't link yet: `UserDetail` only
    /// resolves demo ids (`GET users/{id}` is a follow-up).
    pub linkable: bool,
}

impl LiveFriend {
    pub fn initials(&self) -> String {
        self.display_name.chars().take(2).collect::<String>().to_uppercase()
    }
}

/// VRChat's `last_platform` value as a short label.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // native only
pub fn platform_label(raw: &str) -> String {
    match raw {
        "standalonewindows" => "PC".into(),
        "android" => "Android".into(),
        "ios" => "iOS".into(),
        _ => String::new(),
    }
}

/// Result of one friends fetch.
#[derive(Clone, PartialEq, Debug)]
pub struct FriendsLoad {
    pub friends: Vec<LiveFriend>,
    /// The page cap was hit: the list may be incomplete.
    pub truncated: bool,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // native only
#[derive(Clone, PartialEq, Debug)]
pub enum FriendsError {
    /// 401: the session is gone. The UI signs out and returns to Login.
    Expired,
    /// Anything else (network, 403, 5xx, 429 after backoff). Keep the last list.
    Other(crate::auth::AppError),
}

/// The demo's mock friends as live rows, so the web preview and the live list share
/// one view.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
pub fn from_mock(friends: Vec<mock::Friend>) -> Vec<LiveFriend> {
    friends.into_iter().map(mock_friend).collect()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
fn mock_friend(f: mock::Friend) -> LiveFriend {
    let place = match f.place {
        mock::Place::Instance { world, access, region, key } => {
            let (world_id, instance_no) = key.split_once(':').unwrap_or((key, ""));
            LivePlace::Instance {
                key: key.to_string(),
                world_id: world_id.to_string(),
                world_name: Some(world.to_string()),
                instance_no: instance_no.to_string(),
                access: access_from_label(access),
                region: Some(region.to_string()),
            }
        }
        mock::Place::Private => LivePlace::Private,
        mock::Place::Traveling => LivePlace::Traveling,
        mock::Place::Website => LivePlace::Website,
        mock::Place::Offline => LivePlace::Offline { last_seen: Some(f.last_seen.to_string()) },
    };
    LiveFriend {
        id: f.id.to_string(),
        display_name: f.name.to_string(),
        status: f.status,
        status_description: f.status_desc.to_string(),
        thumb_url: None,
        platform: f.platform.to_string(),
        favorite: f.favorite,
        place,
        linkable: true,
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
fn access_from_label(label: &str) -> Access {
    match label {
        "Friends+" => Access::FriendsPlus,
        "Friends" => Access::Friends,
        "Invite+" => Access::InvitePlus,
        "Invite" => Access::Invite,
        "Group Public" => Access::GroupPublic,
        "Group+" => Access::GroupPlus,
        "Group" => Access::Group,
        _ => Access::Public,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_instance_label_has_no_world_name() {
        let p = LivePlace::from_location(Location::parse("wrld_a:4821~hidden(usr_x)~region(jp)"));
        assert_eq!(p.label(), "Friends+ · JP · #4821");
    }

    #[test]
    fn website_and_unknown_locations() {
        assert_eq!(LivePlace::from_location(Location::parse("offline")), LivePlace::Website);
        assert_eq!(LivePlace::from_location(Location::parse("???")), LivePlace::Private);
    }

    #[test]
    fn mock_mapping_keeps_demo_details() {
        let live = from_mock(mock::friends());
        let alice = live.iter().find(|f| f.id == "usr_alice").unwrap();
        assert_eq!(alice.place.label(), "Sunset Bar · Friends+ · JP");
        match &alice.place {
            LivePlace::Instance { key, world_id, instance_no, .. } => {
                assert_eq!((key.as_str(), world_id.as_str(), instance_no.as_str()), ("wrld_sunset:1201", "wrld_sunset", "1201"));
            }
            other => panic!("{other:?}"),
        }
        assert!(live.iter().any(|f| matches!(f.place, LivePlace::Offline { last_seen: Some(_) })));
    }
}

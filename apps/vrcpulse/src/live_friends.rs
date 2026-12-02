//! People view model shared by the live data (native) and the web demo, plus the pure
//! functions the Friends tab is built from (`group_people`, eng review D9).
//!
//! `mock::Friend` borrows `&'static str` and can't hold API data, so screens render
//! this owned type instead. The demo maps its mock friends into it.

use std::collections::HashMap;

use vrc_protocol::{Access, Location, OffsetDateTime, TrustRank};

use crate::auth::AppError;
use crate::mock::{self, Status};

#[derive(Clone, PartialEq, Debug)]
pub enum LivePlace {
    Instance {
        /// Full location string: equal for everyone in the same instance.
        key: String,
        world_id: String,
        instance_no: String,
        access: Access,
        region: Option<String>,
    },
    Private,
    Traveling,
    /// Active on the website or companion app, not in VRChat.
    Website,
    /// An offline friend; the demo may supply a preformatted last-seen label.
    Offline { last_seen: Option<String> },
}

impl LivePlace {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // native only
    pub fn from_location(loc: Location) -> Self {
        match loc {
            Location::Instance(i) => LivePlace::Instance {
                key: i.key,
                world_id: i.world_id,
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

    pub fn world_id(&self) -> Option<&str> {
        match self {
            LivePlace::Instance { world_id, .. } => Some(world_id),
            _ => None,
        }
    }
}

/// What `GET users/{id}` adds on top of the friends-list data.
#[derive(Clone, PartialEq, Debug)]
pub struct FullProfile {
    pub date_joined: Option<OffsetDateTime>,
    pub last_activity: Option<OffsetDateTime>,
    pub badges: Vec<BadgeInfo>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BadgeInfo {
    pub name: String,
    pub image_url: String,
}

/// Profile detail loading state. Kept across friends refreshes.
#[derive(Clone, PartialEq, Debug)]
pub enum Detail {
    NotLoaded,
    Loading,
    Ready { profile: FullProfile, fetched_at: OffsetDateTime },
    Failed(AppError),
}

#[derive(Clone, PartialEq, Debug)]
pub struct LivePerson {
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
    pub bio: String,
    pub bio_links: Vec<String>,
    pub pronouns: String,
    pub trust: TrustRank,
    pub last_login: Option<OffsetDateTime>,
    pub last_activity: Option<OffsetDateTime>,
    pub detail: Detail,
}

impl LivePerson {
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
    pub friends: Vec<LivePerson>,
    /// The online fetch succeeded, but new offline data is unavailable.
    pub offline_error: Option<AppError>,
    /// The page cap was hit: the list may be incomplete.
    pub truncated: bool,
}

/// Failure of any people or world fetch.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // native only
#[derive(Clone, PartialEq, Debug)]
pub enum FetchError {
    /// 401: the session is gone. The UI signs out and returns to Login.
    Expired,
    /// Anything else (network, 403, 5xx, 429 after backoff). Keep what's on screen.
    Other(AppError),
}

/// A world as instance headers and profiles need it.
#[derive(Clone, PartialEq, Debug)]
pub struct LiveWorld {
    pub id: String,
    pub name: String,
    pub thumb_url: Option<String>,
}

/// One instance section on the Friends tab.
#[derive(Clone, PartialEq, Debug)]
pub struct InstanceGroup {
    pub key: String,
    /// The first member's place; every member shares the same key.
    pub place: LivePlace,
    pub members: Vec<LivePerson>,
}

/// The Friends tab's sections, in display order.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Grouped {
    pub instances: Vec<InstanceGroup>,
    pub elsewhere: Vec<LivePerson>,
    pub website: Vec<LivePerson>,
    pub offline: Vec<LivePerson>,
    /// Everyone in the list who isn't offline, before the search filter.
    pub online_count: usize,
    /// How many people the search filter kept.
    pub shown: usize,
}

/// Groups the online list for display: friends in the same visible instance together
/// (first-seen order), then private/traveling, website, offline. `query` filters by
/// display name, case-insensitively. Ids missing from `people` are skipped.
pub fn group_people(people: &HashMap<String, LivePerson>, order: &[String], query: &str) -> Grouped {
    let q = query.trim().to_lowercase();
    let mut out = Grouped::default();
    for person in order.iter().filter_map(|id| people.get(id)) {
        if !matches!(person.place, LivePlace::Offline { .. }) {
            out.online_count += 1;
        }
        if !q.is_empty() && !person.display_name.to_lowercase().contains(&q) {
            continue;
        }
        out.shown += 1;
        let p = person.clone();
        match &person.place {
            LivePlace::Instance { key, .. } => match out.instances.iter_mut().find(|g| &g.key == key) {
                Some(group) => group.members.push(p),
                None => out.instances.push(InstanceGroup { key: key.clone(), place: person.place.clone(), members: vec![p] }),
            },
            LivePlace::Private | LivePlace::Traveling => out.elsewhere.push(p),
            LivePlace::Website => out.website.push(p),
            LivePlace::Offline { .. } => out.offline.push(p),
        }
    }
    out
}

/// The demo's mock friends as people, so the web preview and the live list share one
/// view.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
pub fn from_mock(friends: Vec<mock::Friend>) -> Vec<LivePerson> {
    friends.into_iter().map(mock_person).collect()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
pub fn mock_person(f: mock::Friend) -> LivePerson {
    let place = match f.place {
        mock::Place::Instance { access, region, key, .. } => {
            let (world_id, instance_no) = key.split_once(':').unwrap_or((key, ""));
            LivePlace::Instance {
                key: key.to_string(),
                world_id: world_id.to_string(),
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
    LivePerson {
        id: f.id.to_string(),
        display_name: f.name.to_string(),
        status: f.status,
        status_description: f.status_desc.to_string(),
        thumb_url: None,
        platform: f.platform.to_string(),
        favorite: f.favorite,
        place,
        bio: f.bio.to_string(),
        bio_links: Vec::new(),
        pronouns: String::new(),
        trust: trust_from_mock(f.trust),
        last_login: vrc_protocol::parse_timestamp(f.last_login),
        last_activity: None,
        detail: Detail::NotLoaded,
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // demo (web) only
fn trust_from_mock(t: mock::Trust) -> TrustRank {
    match t {
        mock::Trust::Visitor => TrustRank::Visitor,
        mock::Trust::NewUser => TrustRank::New,
        mock::Trust::User => TrustRank::User,
        mock::Trust::Known => TrustRank::Known,
        mock::Trust::Trusted => TrustRank::Trusted,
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
pub(crate) mod tests {
    use super::*;

    pub(crate) fn person(id: &str, name: &str, place: LivePlace) -> LivePerson {
        LivePerson {
            id: id.into(),
            display_name: name.into(),
            status: Status::Online,
            status_description: String::new(),
            thumb_url: None,
            platform: String::new(),
            favorite: false,
            place,
            bio: String::new(),
            bio_links: Vec::new(),
            pronouns: String::new(),
            trust: TrustRank::Visitor,
            last_login: None,
            last_activity: None,
            detail: Detail::NotLoaded,
        }
    }

    pub(crate) fn inst(key: &str) -> LivePlace {
        let (world_id, instance_no) = key.split_once(':').unwrap();
        LivePlace::Instance {
            key: key.into(),
            world_id: world_id.into(),
            instance_no: instance_no.into(),
            access: Access::FriendsPlus,
            region: Some("JP".into()),
        }
    }

    fn map(people: &[LivePerson]) -> (HashMap<String, LivePerson>, Vec<String>) {
        (people.iter().map(|p| (p.id.clone(), p.clone())).collect(), people.iter().map(|p| p.id.clone()).collect())
    }

    fn names(people: &[LivePerson]) -> Vec<&str> {
        people.iter().map(|p| p.display_name.as_str()).collect()
    }

    #[test]
    fn groups_by_instance_in_first_seen_order() {
        let (people, order) = map(&[
            person("1", "Ari", inst("wrld_a:1")),
            person("2", "Bo", LivePlace::Website),
            person("3", "Cy", inst("wrld_b:2")),
            person("4", "Di", inst("wrld_a:1")),
            person("5", "Ed", LivePlace::Private),
            person("6", "Fy", LivePlace::Traveling),
            person("7", "Gu", LivePlace::Offline { last_seen: None }),
        ]);
        let g = group_people(&people, &order, "");
        assert_eq!(g.instances.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(), ["wrld_a:1", "wrld_b:2"]);
        assert_eq!(names(&g.instances[0].members), ["Ari", "Di"]);
        assert_eq!(names(&g.elsewhere), ["Ed", "Fy"]);
        assert_eq!(names(&g.website), ["Bo"]);
        assert_eq!(names(&g.offline), ["Gu"]);
        assert_eq!((g.online_count, g.shown), (6, 7));
    }

    #[test]
    fn search_filters_by_name_but_counts_everyone_online() {
        let (people, order) =
            map(&[person("1", "Alice", inst("wrld_a:1")), person("2", "Bob", inst("wrld_a:1")), person("3", "alina", LivePlace::Website)]);
        let g = group_people(&people, &order, "  ALI ");
        assert_eq!(names(&g.instances[0].members), ["Alice"]);
        assert_eq!(names(&g.website), ["alina"]);
        assert_eq!((g.online_count, g.shown), (3, 2));
        let none = group_people(&people, &order, "zzz");
        assert_eq!((none.online_count, none.shown), (3, 0));
        assert!(none.instances.is_empty());
    }

    #[test]
    fn skips_ids_without_a_person() {
        let (people, mut order) = map(&[person("1", "Ari", LivePlace::Website)]);
        order.insert(0, "ghost".into());
        let g = group_people(&people, &order, "");
        assert_eq!((g.online_count, g.shown), (1, 1));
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
        match &alice.place {
            LivePlace::Instance { key, world_id, instance_no, .. } => {
                assert_eq!((key.as_str(), world_id.as_str(), instance_no.as_str()), ("wrld_sunset:1201", "wrld_sunset", "1201"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(alice.trust, TrustRank::Trusted);
        assert!(alice.last_login.is_some(), "mock timestamps parse");
        assert!(live.iter().any(|f| matches!(f.place, LivePlace::Offline { last_seen: Some(_) })));
    }
}

//! People view model shared by the live data (native) and the web demo. The types and
//! the pure functions the Friends tab is built from (`group_people`) live in
//! `vrc-social`; this module re-exports them and maps the demo's mock friends.
//!
//! `mock::Friend` borrows `&'static str` and can't hold API data, so screens render
//! the owned `LivePerson` instead.

#[allow(unused_imports)] // each build uses a different subset
pub use vrc_social::{
    group_people, BadgeInfo, Detail, FetchError, FriendsLoad, FullProfile, Grouped, InstanceGroup, LivePerson, LivePlace, LiveWorld,
};
use vrc_protocol::{Access, TrustRank};

use crate::mock;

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
mod tests {
    use super::*;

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

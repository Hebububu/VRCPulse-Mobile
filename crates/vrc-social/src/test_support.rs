//! Builders shared by the unit tests.

use vrc_protocol::{Access, TrustRank};

use crate::model::{Detail, LivePerson, LivePlace, Status};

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

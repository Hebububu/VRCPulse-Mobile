//! `GET auth/user/friends`: the signed-in user's friends, one page at a time.

use serde::Deserialize;
use serde_json::Value;

use crate::location::Location;
use crate::request::Request;
use crate::user::{null_as_default, UserStatus};

/// Largest page VRChat serves for this endpoint.
pub const MAX_PAGE: u32 = 100;

/// One page of friends. `offline = false` returns friends who are online in VRChat or
/// active on the website/app.
pub fn friends_page(offline: bool, n: u32, offset: u32) -> Request {
    Request::get("auth/user/friends")
        .query("offline", offline.to_string())
        .query("n", n.min(MAX_PAGE).to_string())
        .query("offset", offset.to_string())
}

/// A friend as the friends list returns it (VRChat's `LimitedUserFriend`). Lenient:
/// missing fields default, unknown fields are ignored.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Friend {
    pub id: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub display_name: String,
    #[serde(default)]
    pub status: UserStatus,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_description: String,
    /// Raw location string; see [`Friend::location`].
    #[serde(default, deserialize_with = "null_as_default")]
    pub location: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub bio: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub bio_links: Vec<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub pronouns: String,
    /// Trust and other system tags; see [`crate::user::trust_rank`].
    #[serde(default, deserialize_with = "null_as_default")]
    pub tags: Vec<String>,
    /// Raw ISO-8601; see [`crate::timestamp::parse_timestamp`].
    #[serde(default, rename = "last_login", deserialize_with = "null_as_default")]
    pub last_login: String,
    #[serde(default, rename = "last_activity", deserialize_with = "null_as_default")]
    pub last_activity: String,
    /// `standalonewindows`, `android`, `ios`, or empty.
    #[serde(default, rename = "last_platform", deserialize_with = "null_as_default")]
    pub last_platform: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub current_avatar_thumbnail_image_url: String,
    /// The picture VRChat itself shows for the user (VRC+ icon, profile picture or
    /// avatar thumbnail, already chosen by VRChat). Preferred over the fields below.
    #[serde(default, deserialize_with = "null_as_default")]
    pub icon_url: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub profile_pic_override_thumbnail: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub user_icon: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub profile_pic_override: String,
}

impl Friend {
    pub fn location(&self) -> Location {
        Location::parse(&self.location)
    }

    /// Best small picture: VRChat's own `iconUrl`, then the profile picture thumbnail,
    /// custom icon, profile picture override, and finally the avatar thumbnail.
    pub fn thumb_url(&self) -> Option<&str> {
        [
            &self.icon_url,
            &self.profile_pic_override_thumbnail,
            &self.user_icon,
            &self.profile_pic_override,
            &self.current_avatar_thumbnail_image_url,
        ]
            .into_iter()
            .map(String::as_str)
            .find(|s| !s.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FriendsPage {
    pub friends: Vec<Friend>,
    /// The wire count determines pagination, even when individual rows fail to decode.
    pub raw_len: usize,
}

/// Parses a page, keeping valid entries when an individual row is malformed.
pub fn parse_friends_page(body: &Value) -> Option<FriendsPage> {
    let items = body.as_array()?;
    Some(FriendsPage {
        friends: items.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect(),
        raw_len: items.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::location::Access;
    use crate::request::Method;
    use serde_json::json;

    #[test]
    fn request_shape() {
        let r = friends_page(false, 500, 200);
        assert_eq!(r.method, Method::Get);
        assert_eq!(r.path, "auth/user/friends");
        assert_eq!(
            r.query,
            vec![("offline".into(), "false".into()), ("n".into(), "100".into()), ("offset".into(), "200".into())]
        );
    }

    #[test]
    fn parses_fixture_page() {
        let body = json!([
            {
                "id": "usr_1",
                "displayName": "Alice",
                "status": "join me",
                "statusDescription": "come hang out",
                "location": "wrld_a:1201~hidden(usr_1)~region(jp)",
                "last_platform": "standalonewindows",
                "userIcon": "",
                "profilePicOverride": "https://p/1.png",
                "iconUrl": "https://api.vrchat.cloud/api/1/image/file_ab12/3/256",
                "currentAvatarThumbnailImageUrl": "https://a/1.png",
                "tags": ["system_trust_veteran"],
                "bio": "hi", "bioLinks": null, "pronouns": null,
                "last_login": "2026-11-29T21:48:03.120Z", "last_activity": ""
            },
            { "id": "usr_2", "displayName": "Bob", "status": "active", "location": "offline", "last_platform": "android" },
            { "id": "usr_3", "location": "private" },
            { "id": "usr_4", "displayName": null, "statusDescription": null, "location": null },
            { "displayName": "no id" },
            "garbage"
        ]);
        let page = parse_friends_page(&body).unwrap();
        assert_eq!(page.raw_len, 6, "malformed rows still count toward pagination");
        let page = page.friends;
        assert_eq!(page.len(), 4, "null fields default instead of dropping the friend");

        let alice = &page[0];
        assert_eq!(alice.status, UserStatus::JoinMe);
        assert_eq!(alice.thumb_url(), Some("https://api.vrchat.cloud/api/1/image/file_ab12/3/256"), "iconUrl wins");
        assert_eq!((alice.bio.as_str(), alice.pronouns.as_str()), ("hi", ""));
        assert_eq!(alice.tags, vec!["system_trust_veteran".to_string()]);
        assert_eq!(alice.last_login, "2026-11-29T21:48:03.120Z");
        match alice.location() {
            Location::Instance(i) => {
                assert_eq!(i.access, Access::FriendsPlus);
                assert_eq!(i.region.as_deref(), Some("JP"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(page[1].location(), Location::Offline);
        assert_eq!(page[1].last_platform, "android");
        assert_eq!(page[2].location(), Location::Private);
        assert_eq!(page[2].thumb_url(), None);
        assert_eq!(page[1].thumb_url(), None);
    }

    #[test]
    fn non_array_is_rejected() {
        assert!(parse_friends_page(&json!({"error": "x"})).is_none());
    }
}

//! `GET auth/user/friends`: the signed-in user's friends, one page at a time.

use serde::Deserialize;
use serde_json::Value;

use crate::location::Location;
use crate::request::Request;
use crate::user::UserStatus;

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
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub status: UserStatus,
    #[serde(default)]
    pub status_description: String,
    /// Raw location string; see [`Friend::location`].
    #[serde(default)]
    pub location: String,
    /// `standalonewindows`, `android`, `ios`, or empty.
    #[serde(default, rename = "last_platform")]
    pub last_platform: String,
    #[serde(default)]
    pub current_avatar_thumbnail_image_url: String,
    #[serde(default)]
    pub user_icon: String,
    #[serde(default)]
    pub profile_pic_override: String,
}

impl Friend {
    pub fn location(&self) -> Location {
        Location::parse(&self.location)
    }

    /// Best small picture: custom icon, then profile picture override, then avatar.
    pub fn thumb_url(&self) -> Option<&str> {
        [&self.user_icon, &self.profile_pic_override, &self.current_avatar_thumbnail_image_url]
            .into_iter()
            .map(String::as_str)
            .find(|s| !s.is_empty())
    }
}

/// Parses one page. Entries that aren't objects with an `id` are skipped, so one odd
/// record never hides the whole list.
pub fn parse_friends_page(body: &Value) -> Option<Vec<Friend>> {
    let items = body.as_array()?;
    Some(items.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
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
                "currentAvatarThumbnailImageUrl": "https://a/1.png",
                "tags": ["system_trust_veteran"]
            },
            { "id": "usr_2", "displayName": "Bob", "status": "active", "location": "offline", "last_platform": "android" },
            { "id": "usr_3", "location": "private" },
            { "displayName": "no id" },
            "garbage"
        ]);
        let page = parse_friends_page(&body).unwrap();
        assert_eq!(page.len(), 3);

        let alice = &page[0];
        assert_eq!(alice.status, UserStatus::JoinMe);
        assert_eq!(alice.thumb_url(), Some("https://p/1.png"));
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
    }

    #[test]
    fn non_array_is_rejected() {
        assert!(parse_friends_page(&json!({"error": "x"})).is_none());
    }
}

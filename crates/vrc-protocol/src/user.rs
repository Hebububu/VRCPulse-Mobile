use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::request::Request;

/// A user's presence status as VRChat names it on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UserStatus {
    /// `"join me"`
    JoinMe,
    /// `"active"` (shown as "Online")
    #[default]
    Active,
    /// `"ask me"`
    AskMe,
    /// `"busy"` (shown as "Do Not Disturb")
    Busy,
    /// `"offline"`
    Offline,
    /// A value this build does not know yet. Kept, never a parse failure.
    Other(String),
}

impl UserStatus {
    pub fn from_wire(s: &str) -> Self {
        match s {
            "join me" => Self::JoinMe,
            "active" => Self::Active,
            "ask me" => Self::AskMe,
            "busy" => Self::Busy,
            "offline" => Self::Offline,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn as_wire(&self) -> &str {
        match self {
            Self::JoinMe => "join me",
            Self::Active => "active",
            Self::AskMe => "ask me",
            Self::Busy => "busy",
            Self::Offline => "offline",
            Self::Other(s) => s,
        }
    }
}

impl<'de> Deserialize<'de> for UserStatus {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self::from_wire(&String::deserialize(d)?))
    }
}

/// The signed-in user (`GET auth/user`). Lenient: missing fields default, unknown fields
/// are kept in `extra` so payload drift never breaks login.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentUser {
    pub id: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub status: UserStatus,
    #[serde(default)]
    pub status_description: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub bio_links: Vec<String>,
    #[serde(default)]
    pub pronouns: String,
    #[serde(default)]
    pub current_avatar_thumbnail_image_url: String,
    #[serde(default)]
    pub user_icon: String,
    #[serde(default)]
    pub profile_pic_override: String,
    #[serde(default)]
    pub two_factor_auth_enabled: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A user as `GET users/{userId}` returns it (VRChat's `User`). Lenient like
/// [`CurrentUser`]: missing or null fields default, unknown fields land in `extra`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub display_name: String,
    #[serde(default)]
    pub status: UserStatus,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_description: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub bio: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub bio_links: Vec<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub pronouns: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub tags: Vec<String>,
    /// Raw ISO-8601; see [`crate::timestamp::parse_timestamp`].
    #[serde(default, rename = "last_login", deserialize_with = "null_as_default")]
    pub last_login: String,
    #[serde(default, rename = "last_activity", deserialize_with = "null_as_default")]
    pub last_activity: String,
    /// Plain date, `YYYY-MM-DD`.
    #[serde(default, rename = "date_joined", deserialize_with = "null_as_default")]
    pub date_joined: String,
    #[serde(default, rename = "last_platform", deserialize_with = "null_as_default")]
    pub last_platform: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub location: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub badges: Vec<Badge>,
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
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl User {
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

/// A profile badge (VRChat+, early supporter, ...).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    #[serde(default, deserialize_with = "null_as_default")]
    pub badge_id: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub badge_name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub badge_image_url: String,
}

/// `GET users/{userId}`.
pub fn user(id: &str) -> Request {
    Request::get(format!("users/{}", path_segment(id)))
}

pub fn parse_user(body: &Value) -> Option<User> {
    serde_json::from_value(body.clone()).ok()
}

/// One URL path segment, percent-encoded so an id can never change the path.
pub(crate) fn path_segment(raw: &str) -> String {
    const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');
    utf8_percent_encode(raw, SEGMENT).to_string()
}

/// VRChat's trust rank, from the `system_trust_*` tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TrustRank {
    Visitor,
    New,
    User,
    Known,
    Trusted,
}

/// Highest rank whose tag is present (tags accumulate as a user ranks up). Troll and
/// nuisance tags are ignored (eng review D4).
pub fn trust_rank<S: AsRef<str>>(tags: &[S]) -> TrustRank {
    tags.iter()
        .filter_map(|t| match t.as_ref() {
            "system_trust_veteran" => Some(TrustRank::Trusted),
            "system_trust_trusted" => Some(TrustRank::Known),
            "system_trust_known" => Some(TrustRank::User),
            "system_trust_basic" => Some(TrustRank::New),
            _ => None,
        })
        .max()
        .unwrap_or(TrustRank::Visitor)
}

pub(crate) fn null_as_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_minimal_and_keeps_unknown_fields() {
        let user: CurrentUser = serde_json::from_value(json!({
            "id": "usr_1",
            "displayName": "Ari",
            "status": "ask me",
            "bioLinks": null,
            "someNewField": 7
        }))
        .unwrap();
        assert_eq!(user.display_name, "Ari");
        assert_eq!(user.status, UserStatus::AskMe);
        assert!(user.bio_links.is_empty());
        assert_eq!(user.extra.get("someNewField"), Some(&json!(7)));
    }

    #[test]
    fn unknown_status_is_kept() {
        assert_eq!(UserStatus::from_wire("vibing"), UserStatus::Other("vibing".into()));
        assert_eq!(UserStatus::from_wire("busy").as_wire(), "busy");
    }

    #[test]
    fn parses_user_with_nulls_and_badges() {
        let u = parse_user(&json!({
            "id": "usr_1", "displayName": "Alice", "status": "join me", "bio": null, "bioLinks": null,
            "tags": ["system_trust_basic", "system_trust_known"], "last_login": "2026-11-29T21:48:03.120Z",
            "date_joined": "2019-03-14", "last_platform": "android", "pronouns": null,
            "badges": [{"badgeId": "bdg_1", "badgeName": "Early Supporter", "badgeImageUrl": "https://b/1.png", "showcased": true}],
            "userIcon": "", "profilePicOverride": "https://p/1.png"
        }))
        .unwrap();
        assert_eq!(u.bio, "");
        assert!(u.bio_links.is_empty());
        assert_eq!(u.badges[0].badge_name, "Early Supporter");
        assert_eq!(u.thumb_url(), Some("https://p/1.png"));
        assert_eq!(u.date_joined, "2019-03-14");
        assert_eq!(trust_rank(&u.tags), TrustRank::User);
        assert_eq!(parse_user(&json!({"displayName": "no id"})), None);
    }

    #[test]
    fn user_request_encodes_the_id() {
        assert_eq!(user("usr_ab-12").path, "users/usr_ab-12");
        assert_eq!(user("usr_x/../auth").path, "users/usr_x%2F..%2Fauth");
    }

    #[test]
    fn trust_rank_takes_the_highest_tag() {
        let none: [&str; 0] = [];
        assert_eq!(trust_rank(&none), TrustRank::Visitor);
        assert_eq!(trust_rank(&["system_trust_basic"]), TrustRank::New);
        assert_eq!(trust_rank(&["system_trust_known"]), TrustRank::User);
        assert_eq!(trust_rank(&["system_trust_trusted"]), TrustRank::Known);
        assert_eq!(
            trust_rank(&["system_trust_basic", "system_trust_veteran", "system_trust_known", "system_trust_trusted"]),
            TrustRank::Trusted
        );
        assert_eq!(trust_rank(&["system_troll", "system_trust_known"]), TrustRank::User, "troll tags ignored");
        assert_eq!(trust_rank(&["system_probable_troll"]), TrustRank::Visitor);
    }
}

use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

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

fn null_as_default<'de, D, T>(d: D) -> Result<T, D::Error>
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
}

//! `GET worlds/{worldId}`: a world's name and pictures for instance headers.

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::request::Request;
use crate::user::{null_as_default, path_segment};

pub fn world(id: &str) -> Request {
    Request::get(format!("worlds/{}", path_segment(id)))
}

/// A world (VRChat's `World`). Lenient: missing or null fields default, unknown fields
/// are kept in `extra`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub id: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub author_name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub thumbnail_image_url: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub image_url: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub capacity: u32,
    #[serde(default, deserialize_with = "null_as_default")]
    pub occupants: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl World {
    /// Best small picture: thumbnail, then the full image.
    pub fn thumb_url(&self) -> Option<&str> {
        [&self.thumbnail_image_url, &self.image_url].into_iter().map(String::as_str).find(|s| !s.is_empty())
    }
}

pub fn parse_world(body: &Value) -> Option<World> {
    serde_json::from_value(body.clone()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_encodes_the_id() {
        assert_eq!(world("wrld_a b").path, "worlds/wrld_a%20b");
        assert_eq!(world("wrld_1234-abcd").path, "worlds/wrld_1234-abcd");
    }

    #[test]
    fn parses_with_nulls_and_extras() {
        let w = parse_world(&json!({
            "id": "wrld_1", "name": "The Black Cat", "authorName": null,
            "thumbnailImageUrl": "", "imageUrl": "https://i/1.png", "capacity": 32, "occupants": null,
            "tags": ["system_approved"]
        }))
        .unwrap();
        assert_eq!(w.name, "The Black Cat");
        assert_eq!(w.author_name, "");
        assert_eq!(w.occupants, 0);
        assert_eq!(w.thumb_url(), Some("https://i/1.png"));
        assert!(w.extra.contains_key("tags"));
    }

    #[test]
    fn rejects_bodies_without_an_id() {
        assert_eq!(parse_world(&json!({"name": "x"})), None);
        assert_eq!(parse_world(&json!([])), None);
    }
}

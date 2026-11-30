//! VRChat timestamps. Values arrive as ISO-8601 strings (`last_login`,
//! `last_activity`) or plain dates (`date_joined`); empty or odd values become `None`
//! so the UI can hide the row instead of showing a bogus date.

pub use time::OffsetDateTime;

use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{Date, Time};

/// An ISO-8601 / RFC 3339 timestamp such as `2026-11-29T21:48:03.120Z`, or a plain
/// date (`2019-03-14`, taken as midnight UTC).
pub fn parse_timestamp(raw: &str) -> Option<OffsetDateTime> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Ok(t) = OffsetDateTime::parse(raw, &Rfc3339) {
        return Some(t);
    }
    let date = Date::parse(raw, format_description!("[year]-[month]-[day]")).ok()?;
    Some(date.with_time(Time::MIDNIGHT).assume_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vrchat_shapes() {
        let t = parse_timestamp("2026-11-29T21:48:03.120Z").unwrap();
        assert_eq!((t.year(), u8::from(t.month()), t.day(), t.hour()), (2026, 11, 29, 21));
        let d = parse_timestamp("2019-03-14").unwrap();
        assert_eq!((d.year(), d.day(), d.hour()), (2019, 14, 0));
    }

    #[test]
    fn empty_and_garbage_are_none() {
        assert_eq!(parse_timestamp(""), None);
        assert_eq!(parse_timestamp("   "), None);
        assert_eq!(parse_timestamp("yesterday"), None);
        assert_eq!(parse_timestamp("none"), None);
    }
}

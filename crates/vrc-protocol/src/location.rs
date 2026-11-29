//! VRChat `location` strings: where a user is right now.
//!
//! ```text
//!   "private"                         → Private
//!   "traveling" / "traveling:..."     → Traveling
//!   "offline"                         → Offline (in the online-friends list: website/app)
//!   "wrld_<id>:<inst>~tag~tag(...)"   → Instance
//!   anything else                     → Unknown (callers show it as Private)
//! ```

/// Who may join an instance, as VRChat shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Public,
    /// `hidden(usr_...)`
    FriendsPlus,
    /// `friends(usr_...)`
    Friends,
    /// `private(usr_...)~canRequestInvite`
    InvitePlus,
    /// `private(usr_...)`
    Invite,
    /// `group(grp_...)~groupAccessType(public)`
    GroupPublic,
    /// `group(grp_...)~groupAccessType(plus)`
    GroupPlus,
    /// `group(grp_...)` with `groupAccessType(members)` or none
    Group,
}

impl Access {
    pub fn label(self) -> &'static str {
        match self {
            Self::Public => "Public",
            Self::FriendsPlus => "Friends+",
            Self::Friends => "Friends",
            Self::InvitePlus => "Invite+",
            Self::Invite => "Invite",
            Self::GroupPublic => "Group Public",
            Self::GroupPlus => "Group+",
            Self::Group => "Group",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// The full location string; equal for everyone in the same instance.
    pub key: String,
    pub world_id: String,
    /// The instance name before the first `~` (usually a number).
    pub instance_no: String,
    pub access: Access,
    /// Upper-cased region code (`US`, `JP`, `EU`, `USE`), when the tag is present.
    pub region: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    Instance(Instance),
    Private,
    Traveling,
    /// Signed in but not in VRChat (website or companion app), or truly offline.
    Offline,
    /// A shape this build doesn't know. Kept for logging, never a parse failure.
    Unknown(String),
}

impl Location {
    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim();
        match raw {
            "private" => return Self::Private,
            "offline" => return Self::Offline,
            "traveling" => return Self::Traveling,
            _ => {}
        }
        if raw.starts_with("traveling:") {
            return Self::Traveling;
        }
        parse_instance(raw).map(Self::Instance).unwrap_or_else(|| Self::Unknown(raw.to_string()))
    }
}

fn parse_instance(raw: &str) -> Option<Instance> {
    let (world_id, rest) = raw.split_once(':')?;
    if !world_id.starts_with("wrld_") || rest.is_empty() {
        return None;
    }
    let mut parts = rest.split('~');
    let instance_no = parts.next().filter(|s| !s.is_empty())?.to_string();

    let (mut hidden, mut friends, mut private, mut can_request, mut group) = (false, false, false, false, false);
    let mut group_access: Option<&str> = None;
    let mut region = None;
    for tag in parts {
        let (name, arg) = match tag.split_once('(') {
            Some((n, a)) => (n, a.strip_suffix(')')),
            None => (tag, None),
        };
        match name {
            "hidden" => hidden = true,
            "friends" => friends = true,
            "private" => private = true,
            "canRequestInvite" => can_request = true,
            "group" => group = true,
            "groupAccessType" => group_access = arg,
            "region" => region = arg.filter(|r| !r.is_empty()).map(str::to_uppercase),
            _ => {}
        }
    }
    let access = if group {
        match group_access {
            Some("public") => Access::GroupPublic,
            Some("plus") => Access::GroupPlus,
            _ => Access::Group,
        }
    } else if hidden {
        Access::FriendsPlus
    } else if friends {
        Access::Friends
    } else if private && can_request {
        Access::InvitePlus
    } else if private {
        Access::Invite
    } else {
        Access::Public
    };
    Some(Instance { key: raw.to_string(), world_id: world_id.to_string(), instance_no, access, region })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(raw: &str) -> Instance {
        match Location::parse(raw) {
            Location::Instance(i) => i,
            other => panic!("{raw} parsed as {other:?}"),
        }
    }

    #[test]
    fn special_locations() {
        assert_eq!(Location::parse("private"), Location::Private);
        assert_eq!(Location::parse("traveling"), Location::Traveling);
        assert_eq!(Location::parse("traveling:wrld_x:123~region(jp)"), Location::Traveling);
        assert_eq!(Location::parse("offline"), Location::Offline);
        assert_eq!(Location::parse(""), Location::Unknown(String::new()));
        assert_eq!(Location::parse("somewhere"), Location::Unknown("somewhere".into()));
        assert_eq!(Location::parse("wrld_abc:"), Location::Unknown("wrld_abc:".into()));
        assert_eq!(Location::parse("usr_abc:123"), Location::Unknown("usr_abc:123".into()));
    }

    #[test]
    fn public_instance_with_region() {
        let i = inst("wrld_4cf554b4-430c-4f8f-b53e-1f294eed230b:12345~region(jp)");
        assert_eq!(i.world_id, "wrld_4cf554b4-430c-4f8f-b53e-1f294eed230b");
        assert_eq!(i.instance_no, "12345");
        assert_eq!(i.access, Access::Public);
        assert_eq!(i.region.as_deref(), Some("JP"));
        assert_eq!(i.key, "wrld_4cf554b4-430c-4f8f-b53e-1f294eed230b:12345~region(jp)");
    }

    #[test]
    fn public_instance_without_tags() {
        let i = inst("wrld_a:777");
        assert_eq!((i.access, i.region), (Access::Public, None));
    }

    #[test]
    fn access_types() {
        assert_eq!(inst("wrld_a:1~hidden(usr_x)~region(us)").access, Access::FriendsPlus);
        assert_eq!(inst("wrld_a:1~friends(usr_x)~region(eu)").access, Access::Friends);
        assert_eq!(inst("wrld_a:1~private(usr_x)~canRequestInvite~region(us)").access, Access::InvitePlus);
        assert_eq!(inst("wrld_a:1~private(usr_x)~nonce(abc)").access, Access::Invite);
        assert_eq!(inst("wrld_a:1~group(grp_x)~groupAccessType(public)").access, Access::GroupPublic);
        assert_eq!(inst("wrld_a:1~group(grp_x)~groupAccessType(plus)").access, Access::GroupPlus);
        assert_eq!(inst("wrld_a:1~group(grp_x)~groupAccessType(members)").access, Access::Group);
        assert_eq!(inst("wrld_a:1~group(grp_x)").access, Access::Group);
    }

    #[test]
    fn named_instance_and_use_region() {
        let i = inst("wrld_a:MyRoom~hidden(usr_x)~region(use)");
        assert_eq!(i.instance_no, "MyRoom");
        assert_eq!(i.region.as_deref(), Some("USE"));
    }
}

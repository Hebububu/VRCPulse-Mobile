//! Sample data for the UI scaffold. Replaced by vrc-engine once the core crates exist.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    JoinMe,
    Online,
    AskMe,
    Busy,
    Offline,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::JoinMe => "Join Me",
            Status::Online => "Online",
            Status::AskMe => "Ask Me",
            Status::Busy => "Do Not Disturb",
            Status::Offline => "Offline",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Status::JoinMe => "status-joinme",
            Status::Online => "status-online",
            Status::AskMe => "status-askme",
            Status::Busy => "status-busy",
            Status::Offline => "status-offline",
        }
    }

    pub const SELECTABLE: [Status; 4] = [Status::JoinMe, Status::Online, Status::AskMe, Status::Busy];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trust {
    Visitor,
    NewUser,
    User,
    Known,
    Trusted,
}

impl Trust {
    pub fn label(self) -> &'static str {
        match self {
            Trust::Visitor => "Visitor",
            Trust::NewUser => "New User",
            Trust::User => "User",
            Trust::Known => "Known User",
            Trust::Trusted => "Trusted User",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// A visible instance: world name, access type, region, shared key for grouping.
    Instance { world: &'static str, access: &'static str, region: &'static str, key: &'static str },
    Private,
    Traveling,
    /// Logged in on the website or app, not in the game.
    Website,
    Offline,
}

impl Place {
    pub fn label(&self) -> String {
        match self {
            Place::Instance { world, access, region, .. } => format!("{world} · {access} · {region}"),
            Place::Private => "Private instance".into(),
            Place::Traveling => "Traveling…".into(),
            Place::Website => "On website".into(),
            Place::Offline => "Offline".into(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Friend {
    pub id: &'static str,
    pub name: &'static str,
    pub status: Status,
    pub status_desc: &'static str,
    pub place: Place,
    pub trust: Trust,
    pub platform: &'static str,
    pub bio: &'static str,
    pub note: &'static str,
    pub favorite: bool,
    pub last_seen: &'static str,
    /// ISO-8601, as VRChat sends `last_login` (rendered through `i18n::time_since`).
    pub last_login: &'static str,
}

impl Friend {
    pub fn initials(&self) -> String {
        self.name.chars().take(2).collect::<String>().to_uppercase()
    }
}

const SUNSET_BAR: Place = Place::Instance {
    world: "Sunset Bar",
    access: "Friends+",
    region: "JP",
    key: "wrld_sunset:1201",
};
const BLACK_CAT: Place = Place::Instance {
    world: "The Black Cat",
    access: "Public",
    region: "US",
    key: "wrld_blackcat:8842",
};

pub fn friends() -> Vec<Friend> {
    vec![
        Friend {
            id: "usr_alice",
            name: "Alice",
            status: Status::JoinMe,
            status_desc: "come hang out!",
            place: SUNSET_BAR,
            trust: Trust::Trusted,
            platform: "PC",
            bio: "World builder. Usually around JP evenings.",
            note: "Met at the Sunset Bar opening",
            favorite: true,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_bob",
            name: "Bob",
            status: Status::Online,
            status_desc: "",
            place: SUNSET_BAR,
            trust: Trust::Known,
            platform: "Quest",
            bio: "Quest player, DJ on weekends.",
            note: "",
            favorite: true,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_chen",
            name: "Chen",
            status: Status::AskMe,
            status_desc: "recording a video",
            place: BLACK_CAT,
            trust: Trust::User,
            platform: "PC",
            bio: "",
            note: "",
            favorite: false,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_dana",
            name: "Dana",
            status: Status::Busy,
            status_desc: "work meeting",
            place: Place::Private,
            trust: Trust::Trusted,
            platform: "PC",
            bio: "Avatar artist.",
            note: "Commissions open in Jan",
            favorite: false,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_emil",
            name: "Emil",
            status: Status::Online,
            status_desc: "",
            place: Place::Traveling,
            trust: Trust::NewUser,
            platform: "Android",
            bio: "",
            note: "",
            favorite: false,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_fumi",
            name: "Fumi",
            status: Status::Online,
            status_desc: "",
            place: Place::Website,
            trust: Trust::Known,
            platform: "Web",
            bio: "",
            note: "",
            favorite: true,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_gwen",
            name: "Gwen",
            status: Status::Offline,
            status_desc: "",
            place: Place::Offline,
            trust: Trust::User,
            platform: "PC",
            bio: "Mostly weekends.",
            note: "",
            favorite: false,
            last_seen: "2 h ago",
            last_login: "2026-11-29T22:00:00Z",
        },
        Friend {
            id: "usr_hiro",
            name: "Hiro",
            status: Status::Offline,
            status_desc: "",
            place: Place::Offline,
            trust: Trust::Visitor,
            platform: "Quest",
            bio: "",
            note: "",
            favorite: false,
            last_seen: "3 d ago",
            last_login: "2026-11-27T10:00:00Z",
        },
    ]
}


#[derive(Clone, PartialEq, Debug)]
pub enum FeedKind {
    Online,
    Offline,
    Location,
    Status,
    /// Time range when the app was not collecting (iOS sleep, process stopped).
    Gap,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FeedEntry {
    pub time: &'static str,
    pub kind: FeedKind,
    pub friend: &'static str,
    pub detail: &'static str,
    /// Found by a resync after a gap: the exact time is unknown.
    pub approximate: bool,
}

pub fn feed() -> Vec<FeedEntry> {
    vec![
        FeedEntry { time: "21:42", kind: FeedKind::Location, friend: "Bob", detail: "joined Sunset Bar (with Alice)", approximate: false },
        FeedEntry { time: "21:40", kind: FeedKind::Online, friend: "Bob", detail: "came online", approximate: false },
        FeedEntry { time: "21:31", kind: FeedKind::Status, friend: "Chen", detail: "Ask Me · recording a video", approximate: false },
        FeedEntry { time: "21:05", kind: FeedKind::Location, friend: "Alice", detail: "joined Sunset Bar", approximate: false },
        FeedEntry { time: "19:10–21:00", kind: FeedKind::Online, friend: "Dana", detail: "came online", approximate: true },
        FeedEntry { time: "19:10–21:00", kind: FeedKind::Gap, friend: "", detail: "Not collected: the app was asleep", approximate: false },
        FeedEntry { time: "19:08", kind: FeedKind::Offline, friend: "Gwen", detail: "went offline", approximate: false },
    ]
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

// ---------------------------------------------------------------------------
// Users who are not friends (search results, requests, group members)
// ---------------------------------------------------------------------------

/// How the signed-in user relates to another user.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Relation {
    Friend,
    /// They sent you a friend request.
    Incoming,
    /// You sent them a friend request.
    Outgoing,
    None,
}

pub fn others() -> Vec<Friend> {
    vec![
        Friend {
            id: "usr_ivy",
            name: "Ivy",
            status: Status::Online,
            status_desc: "looking for a group",
            place: Place::Private,
            trust: Trust::Known,
            platform: "PC",
            bio: "Photographer. DM for world shoots.",
            note: "",
            favorite: false,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_jun",
            name: "Jun",
            status: Status::AskMe,
            status_desc: "",
            place: Place::Website,
            trust: Trust::User,
            platform: "Quest",
            bio: "",
            note: "",
            favorite: false,
            last_seen: "now",
            last_login: "2026-11-29T23:50:00Z",
        },
        Friend {
            id: "usr_kai",
            name: "Kai",
            status: Status::Offline,
            status_desc: "",
            place: Place::Offline,
            trust: Trust::Trusted,
            platform: "PC",
            bio: "Runs the Lantern Club group.",
            note: "",
            favorite: false,
            last_seen: "1 d ago",
            last_login: "2026-11-29T10:00:00Z",
        },
    ]
}

/// Any known user, friend or not.
pub fn user(id: &str) -> Option<Friend> {
    friends().into_iter().chain(others()).find(|f| f.id == id)
}

pub fn relation(id: &str) -> Relation {
    match id {
        "usr_ivy" => Relation::Incoming,
        "usr_jun" => Relation::Outgoing,
        _ if friends().iter().any(|f| f.id == id) => Relation::Friend,
        _ => Relation::None,
    }
}

// ---------------------------------------------------------------------------
// Profile details (Info and Activity tabs of a user page)
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct ProfileDetail {
    pub pronouns: &'static str,
    pub avatar_id: &'static str,
    pub avatar_cloning: bool,
    pub represented_group: Option<&'static str>,
    pub home_world: &'static str,
    pub bio_links: &'static [&'static str],
    pub relationship: &'static [&'static str],
    pub last_activity: &'static str,
    pub play_time: &'static str,
    pub join_count: u32,
    pub time_together: &'static str,
    /// Local memo, kept on this device only. The VRChat note is `Friend::note`.
    pub memo: &'static str,
    pub groups: &'static [&'static str],
    pub worlds: &'static [&'static str],
    pub avatars: &'static [&'static str],
}

pub fn profile(id: &str) -> ProfileDetail {
    match id {
        "usr_alice" => ProfileDetail {
            pronouns: "she/her",
            avatar_id: "avtr_fox",
            avatar_cloning: true,
            represented_group: Some("grp_builders"),
            home_world: "wrld_sunset",
            bio_links: &["twitter.com/alice_builds", "booth.pm/alice"],
            relationship: &["Friended · Mar 2024", "Renamed from \"alice_vr\" · Aug 2024"],
            last_activity: "now",
            play_time: "412 h",
            join_count: 37,
            time_together: "58 h",
            memo: "Ask about the night market world",
            groups: &["grp_builders", "grp_lantern"],
            worlds: &["wrld_sunset"],
            avatars: &["avtr_fox"],
        },
        "usr_dana" => ProfileDetail {
            pronouns: "they/them",
            avatar_id: "avtr_bunny",
            avatar_cloning: false,
            represented_group: Some("grp_lantern"),
            home_world: "wrld_garden",
            bio_links: &["dana.art"],
            relationship: &["Friended · Jan 2023"],
            last_activity: "now",
            play_time: "1,204 h",
            join_count: 12,
            time_together: "21 h",
            memo: "",
            groups: &["grp_lantern"],
            worlds: &[],
            avatars: &["avtr_bunny"],
        },
        "usr_kai" => ProfileDetail {
            pronouns: "",
            avatar_id: "avtr_fox",
            avatar_cloning: false,
            represented_group: Some("grp_lantern"),
            home_world: "wrld_blackcat",
            bio_links: &[],
            relationship: &[],
            last_activity: "1 d ago",
            play_time: "—",
            join_count: 0,
            time_together: "—",
            memo: "",
            groups: &["grp_lantern"],
            worlds: &["wrld_blackcat"],
            avatars: &[],
        },
        _ => ProfileDetail {
            pronouns: "",
            avatar_id: "avtr_robot",
            avatar_cloning: false,
            represented_group: None,
            home_world: "wrld_blackcat",
            bio_links: &[],
            relationship: &["Friended · Jun 2025"],
            last_activity: "2 h ago",
            play_time: "96 h",
            join_count: 4,
            time_together: "3 h",
            memo: "",
            groups: &["grp_lantern"],
            worlds: &[],
            avatars: &[],
        },
    }
}

/// Time online per weekday (Mon..Sun) and hour (0..23), as heatmap levels 0..4.
pub fn activity(id: &str) -> Vec<[u8; 24]> {
    let seed = id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    (0..7)
        .map(|d| {
            let mut row = [0u8; 24];
            for (h, cell) in row.iter_mut().enumerate() {
                let evening = (19..=23).contains(&h) || h <= 1;
                let weekend = d >= 5;
                let noise = (seed.wrapping_mul((d * 24 + h + 1) as u32) >> 7) % 3;
                let base: u8 = match (evening, weekend) {
                    (true, true) => 3,
                    (true, false) => 2,
                    (false, true) if h >= 13 => 1,
                    _ => 0,
                };
                *cell = if base == 0 { 0 } else { (base + noise as u8 - 1).min(4) };
            }
            row
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Avatars
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct AvatarInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub author_id: &'static str,
    pub author: &'static str,
    pub platforms: &'static [&'static str],
    pub public: bool,
    /// Uploaded by the signed-in user.
    pub mine: bool,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub performance: &'static str,
    pub version: u32,
    pub created: &'static str,
    pub updated: &'static str,
    pub time_spent: &'static str,
    pub memo: &'static str,
}

impl AvatarInfo {
    pub fn initials(&self) -> String {
        initials(self.name)
    }
}

pub fn avatars() -> Vec<AvatarInfo> {
    vec![
        AvatarInfo { id: "avtr_fox", name: "Kitsune v3", author_id: "usr_alice", author: "Alice", platforms: &["PC", "Quest"], public: true, mine: false, description: "Fox with toggleable lanterns.", tags: &["fox", "lanterns", "cute"], performance: "Good", version: 14, created: "Feb 2024", updated: "Oct 2026", time_spent: "6 h", memo: "" },
        AvatarInfo { id: "avtr_bunny", name: "Moon Bunny", author_id: "usr_dana", author: "Dana", platforms: &["PC"], public: false, mine: false, description: "", tags: &["bunny"], performance: "Medium", version: 3, created: "Jul 2025", updated: "Sep 2026", time_spent: "—", memo: "" },
        AvatarInfo { id: "avtr_robot", name: "Tin Helper", author_id: "", author: "You", platforms: &["PC", "Quest", "iOS"], public: true, mine: true, description: "Small robot, Quest friendly.", tags: &["robot", "quest"], performance: "Excellent", version: 8, created: "Jan 2025", updated: "Nov 2026", time_spent: "120 h", memo: "Default for crowded instances" },
        AvatarInfo { id: "avtr_knight", name: "Night Knight", author_id: "", author: "You", platforms: &["PC"], public: false, mine: true, description: "Armor set, work in progress.", tags: &["armor", "wip"], performance: "Poor", version: 2, created: "Oct 2026", updated: "Nov 2026", time_spent: "4 h", memo: "" },
        AvatarInfo { id: "avtr_cat", name: "Desk Cat", author_id: "", author: "You", platforms: &["PC", "Quest"], public: true, mine: true, description: "", tags: &["cat"], performance: "Good", version: 5, created: "May 2025", updated: "Aug 2026", time_spent: "38 h", memo: "" },
    ]
}

pub fn avatar(id: &str) -> Option<AvatarInfo> {
    avatars().into_iter().find(|a| a.id == id)
}

/// The avatar the signed-in user is wearing.
pub const CURRENT_AVATAR: &str = "avtr_robot";

// ---------------------------------------------------------------------------
// Worlds and instances
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct WorldInstance {
    pub id: &'static str,
    pub access: &'static str,
    pub region: &'static str,
    pub users: u32,
    pub capacity: u32,
    pub friends: &'static [&'static str],
}

#[derive(Clone, PartialEq, Debug)]
pub struct WorldInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    pub mine: bool,
    pub published: bool,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub platforms: &'static [&'static str],
    pub capacity: u32,
    pub visits: &'static str,
    pub favorites: &'static str,
    pub created: &'static str,
    pub updated: &'static str,
    pub instances: Vec<WorldInstance>,
    pub visit_history: &'static [&'static str],
}

impl WorldInfo {
    pub fn initials(&self) -> String {
        initials(self.name)
    }
}

pub fn worlds() -> Vec<WorldInfo> {
    vec![
        WorldInfo {
            id: "wrld_sunset", name: "Sunset Bar", author: "Alice", mine: false, published: true,
            description: "A rooftop bar that is always at golden hour.",
            tags: &["chill", "bar", "music"], platforms: &["PC", "Quest"], capacity: 32,
            visits: "1.2M", favorites: "88k", created: "Apr 2023", updated: "Oct 2026",
            instances: vec![
                WorldInstance { id: "1201", access: "Friends+", region: "JP", users: 9, capacity: 32, friends: &["usr_alice", "usr_bob"] },
                WorldInstance { id: "4410", access: "Public", region: "US", users: 27, capacity: 32, friends: &[] },
            ],
            visit_history: &["Yesterday · 2 h 10 m", "Nov 20 · 45 m"],
        },
        WorldInfo {
            id: "wrld_blackcat", name: "The Black Cat", author: "Kai", mine: false, published: true,
            description: "Cozy cafe and social hub.",
            tags: &["social", "cafe"], platforms: &["PC", "Quest"], capacity: 40,
            visits: "18M", favorites: "1.1M", created: "2019", updated: "Sep 2026",
            instances: vec![WorldInstance { id: "8842", access: "Public", region: "US", users: 38, capacity: 40, friends: &["usr_chen"] }],
            visit_history: &["Nov 25 · 1 h 5 m"],
        },
        WorldInfo {
            id: "wrld_garden", name: "Lantern Garden", author: "You", mine: true, published: true,
            description: "Quiet garden with floating lanterns.",
            tags: &["chill", "nature"], platforms: &["PC", "Quest"], capacity: 16,
            visits: "4.3k", favorites: "610", created: "Mar 2025", updated: "Nov 2026",
            instances: vec![], visit_history: &["Nov 26 · 30 m"],
        },
        WorldInfo {
            id: "wrld_lab", name: "Shader Lab", author: "You", mine: true, published: false,
            description: "Testing ground. Not finished.",
            tags: &["wip"], platforms: &["PC"], capacity: 8,
            visits: "12", favorites: "1", created: "Nov 2026", updated: "Nov 2026",
            instances: vec![], visit_history: &[],
        },
    ]
}

pub fn world(id: &str) -> Option<WorldInfo> {
    worlds().into_iter().find(|w| w.id == id)
}

/// The signed-in user's home world.
pub const HOME_WORLD: &str = "wrld_garden";
pub const INSTANCE_ACCESS: [vrc_protocol::Access; 6] = [
    vrc_protocol::Access::Public,
    vrc_protocol::Access::FriendsPlus,
    vrc_protocol::Access::Friends,
    vrc_protocol::Access::InvitePlus,
    vrc_protocol::Access::Invite,
    vrc_protocol::Access::Group,
];
pub const REGIONS: [&str; 4] = ["US West", "US East", "Europe", "Japan"];

// ---------------------------------------------------------------------------
// Groups
// ---------------------------------------------------------------------------

/// The signed-in user's membership in a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Membership {
    Owner,
    Member,
    /// You asked to join and are waiting.
    Pending,
    /// They invited you.
    Invited,
    Blocked,
    None,
}

#[derive(Clone, PartialEq, Debug)]
pub struct GroupPost {
    pub title: &'static str,
    pub body: &'static str,
    pub date: &'static str,
}

#[derive(Clone, PartialEq, Debug)]
pub struct GroupInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub short_code: &'static str,
    pub owner: &'static str,
    pub members: u32,
    pub description: &'static str,
    pub rules: &'static str,
    pub tags: &'static [&'static str],
    pub membership: Membership,
    /// Shown on your profile.
    pub visible: bool,
    pub role: &'static str,
    pub posts: Vec<GroupPost>,
    /// (title, when)
    pub events: &'static [(&'static str, &'static str)],
    /// (world id, access, users)
    pub instances: &'static [(&'static str, &'static str, u32)],
    pub member_ids: &'static [&'static str],
    pub photos: u32,
}

impl GroupInfo {
    pub fn initials(&self) -> String {
        initials(self.name)
    }
}

pub fn groups() -> Vec<GroupInfo> {
    vec![
        GroupInfo {
            id: "grp_lantern", name: "Lantern Club", short_code: "LNTRN.4021", owner: "Kai", members: 1840,
            description: "Weekly chill meetups in cozy worlds.", rules: "Be kind. No recording without asking.",
            tags: &["social", "chill"], membership: Membership::Member, visible: true, role: "Member",
            posts: vec![GroupPost { title: "Friday meetup moved", body: "This week we meet Saturday 21:00 JST in Lantern Garden.", date: "Nov 26" }],
            events: &[("Saturday meetup", "Sat 21:00"), ("Photo walk", "Dec 3, 20:00")],
            instances: &[("wrld_garden", "Group · JP", 12)],
            member_ids: &["usr_alice", "usr_dana", "usr_gwen", "usr_kai"],
            photos: 24,
        },
        GroupInfo {
            id: "grp_builders", name: "World Builders JP", short_code: "WBJP.1100", owner: "You", members: 520,
            description: "Udon tips, world reviews, and build nights.", rules: "Share sources when you can.",
            tags: &["creators", "udon"], membership: Membership::Owner, visible: true, role: "Owner",
            posts: vec![], events: &[("Build night", "Wed 22:00")], instances: &[],
            member_ids: &["usr_alice"], photos: 6,
        },
        GroupInfo {
            id: "grp_dj", name: "Night DJ Collective", short_code: "NDJ.7788", owner: "Bob", members: 230,
            description: "DJ sets every weekend.", rules: "",
            tags: &["music"], membership: Membership::Invited, visible: false, role: "",
            posts: vec![], events: &[], instances: &[], member_ids: &["usr_bob"], photos: 0,
        },
        GroupInfo {
            id: "grp_photo", name: "Lens & Light", short_code: "LENS.3003", owner: "Ivy", members: 3100,
            description: "VRChat photography.", rules: "",
            tags: &["photography"], membership: Membership::Pending, visible: false, role: "",
            posts: vec![], events: &[], instances: &[], member_ids: &["usr_ivy"], photos: 140,
        },
        GroupInfo {
            id: "grp_spam", name: "Free Credits Now", short_code: "FREE.0000", owner: "unknown", members: 12,
            description: "", rules: "",
            tags: &[], membership: Membership::Blocked, visible: false, role: "",
            posts: vec![], events: &[], instances: &[], member_ids: &[], photos: 0,
        },
    ]
}

pub fn group(id: &str) -> Option<GroupInfo> {
    groups().into_iter().find(|g| g.id == id)
}

// ---------------------------------------------------------------------------
// Notifications (the inbox on the Alerts tab)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotifKind {
    FriendRequest,
    Invite,
    RequestInvite,
    InviteResponse,
    Boop,
    GroupInvite,
    GroupAnnouncement,
    GroupEvent,
}

impl NotifKind {
    pub fn label(self) -> &'static str {
        match self {
            NotifKind::FriendRequest => "Friend request",
            NotifKind::Invite => "Invite",
            NotifKind::RequestInvite => "Invite request",
            NotifKind::InviteResponse => "Invite reply",
            NotifKind::Boop => "Boop",
            NotifKind::GroupInvite => "Group invite",
            NotifKind::GroupAnnouncement => "Group post",
            NotifKind::GroupEvent => "Group event",
        }
    }

    pub fn is_group(self) -> bool {
        matches!(self, NotifKind::GroupInvite | NotifKind::GroupAnnouncement | NotifKind::GroupEvent)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Notification {
    pub id: &'static str,
    pub kind: NotifKind,
    /// A user id, or a group id for group notifications.
    pub from_id: &'static str,
    pub from: &'static str,
    pub detail: &'static str,
    pub time: &'static str,
    pub unread: bool,
}

pub fn notifications() -> Vec<Notification> {
    vec![
        Notification { id: "n1", kind: NotifKind::Invite, from_id: "usr_alice", from: "Alice", detail: "Sunset Bar · Friends+ · JP", time: "21:44", unread: true },
        Notification { id: "n2", kind: NotifKind::FriendRequest, from_id: "usr_ivy", from: "Ivy", detail: "wants to be friends", time: "21:20", unread: true },
        Notification { id: "n3", kind: NotifKind::RequestInvite, from_id: "usr_bob", from: "Bob", detail: "asked to join you", time: "20:58", unread: true },
        Notification { id: "n4", kind: NotifKind::Boop, from_id: "usr_chen", from: "Chen", detail: "booped you", time: "20:10", unread: false },
        Notification { id: "n5", kind: NotifKind::GroupInvite, from_id: "grp_dj", from: "Night DJ Collective", detail: "invited you to join", time: "Yesterday", unread: false },
        Notification { id: "n6", kind: NotifKind::GroupAnnouncement, from_id: "grp_lantern", from: "Lantern Club", detail: "Friday meetup moved", time: "Nov 26", unread: false },
        Notification { id: "n7", kind: NotifKind::InviteResponse, from_id: "usr_dana", from: "Dana", detail: "\"Busy right now, maybe later\"", time: "Nov 25", unread: false },
        Notification { id: "n8", kind: NotifKind::GroupEvent, from_id: "grp_lantern", from: "Lantern Club", detail: "Saturday meetup starts in 1 hour", time: "Nov 24", unread: false },
    ]
}

/// Invite and invite-reply message templates. VRChat keeps a short list per account.
pub fn invite_messages() -> Vec<&'static str> {
    vec!["Come hang out!", "We're at the bar, join us", "Event starting soon", "Busy right now, maybe later"]
}

// ---------------------------------------------------------------------------
// Favorites
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FavKind {
    Friends,
    Worlds,
    Avatars,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FavoriteGroup {
    pub id: &'static str,
    pub kind: FavKind,
    pub name: &'static str,
    pub items: &'static [&'static str],
    pub limit: u32,
}

pub fn favorite_groups() -> Vec<FavoriteGroup> {
    vec![
        FavoriteGroup { id: "friend-1", kind: FavKind::Friends, name: "Close friends", items: &["usr_alice", "usr_bob"], limit: 150 },
        FavoriteGroup { id: "friend-2", kind: FavKind::Friends, name: "Creators", items: &["usr_fumi"], limit: 150 },
        FavoriteGroup { id: "friend-3", kind: FavKind::Friends, name: "Group 3", items: &[], limit: 150 },
        FavoriteGroup { id: "world-1", kind: FavKind::Worlds, name: "Hangouts", items: &["wrld_sunset", "wrld_blackcat"], limit: 100 },
        FavoriteGroup { id: "world-2", kind: FavKind::Worlds, name: "Photo spots", items: &["wrld_garden"], limit: 100 },
        FavoriteGroup { id: "avatar-1", kind: FavKind::Avatars, name: "Daily", items: &["avtr_fox", "avtr_cat"], limit: 50 },
    ]
}

// ---------------------------------------------------------------------------
// Moderation (your blocks, mutes, and avatar overrides)
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct ModerationEntry {
    pub user: &'static str,
    pub kind: ModerationKind,
    pub since: &'static str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ModerationKind {
    Blocked,
    Muted,
    AvatarHidden,
    AvatarShown,
    InteractionOff,
    ChatboxHidden,
}

impl ModerationKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blocked => "Blocked",
            Self::Muted => "Muted",
            Self::AvatarHidden => "Avatar hidden",
            Self::AvatarShown => "Avatar always shown",
            Self::InteractionOff => "Avatar interaction off",
            Self::ChatboxHidden => "Chatbox hidden",
        }
    }
}

pub fn moderations() -> Vec<ModerationEntry> {
    use ModerationKind::*;
    vec![
        ModerationEntry { user: "LoudGuy", kind: Blocked, since: "Oct 2026" },
        ModerationEntry { user: "MicSpammer", kind: Muted, since: "Nov 2026" },
        ModerationEntry { user: "Sparkles", kind: AvatarHidden, since: "Sep 2026" },
        ModerationEntry { user: "Alice", kind: AvatarShown, since: "Mar 2024" },
        ModerationEntry { user: "Grabby", kind: InteractionOff, since: "Aug 2026" },
        ModerationEntry { user: "Typer", kind: ChatboxHidden, since: "Jul 2026" },
    ]
}

// ---------------------------------------------------------------------------
// Profile media and status presets
// ---------------------------------------------------------------------------

/// Uploaded images in the signed-in user's VRChat gallery: (id, label).
pub const GALLERY_ICONS: [(&str, &str); 4] = [("icon_1", "Fox"), ("icon_2", "Moon"), ("icon_3", "Robot"), ("icon_4", "Cat")];
pub const GALLERY_PHOTOS: [(&str, &str); 3] = [("photo_1", "Sunset"), ("photo_2", "Garden"), ("photo_3", "Cafe")];

/// Saved status + status text combinations.
pub fn status_presets_owned() -> Vec<(Status, String)> {
    [(Status::JoinMe, "come hang out!"), (Status::Busy, "working"), (Status::AskMe, "recording")]
        .into_iter()
        .map(|(s, t)| (s, t.to_string()))
        .collect()
}

/// The signed-in user has VRC+ (unlocks icons, banners, and profile backgrounds).
pub const HAS_VRC_PLUS: bool = true;

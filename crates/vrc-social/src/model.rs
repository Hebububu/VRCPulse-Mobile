//! People as the Friends tab and profiles show them, built from VRChat's friend and
//! user payloads. Owned types: the engine's state, the web demo and the UI share them.

use vrc_protocol::{parse_timestamp, trust_rank, Access, Friend, Location, OffsetDateTime, TrustRank, User, UserStatus, World};

/// A user's status as the app shows it.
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

    pub fn from_user_status(s: &UserStatus) -> Self {
        match s {
            UserStatus::JoinMe => Status::JoinMe,
            UserStatus::AskMe => Status::AskMe,
            UserStatus::Busy => Status::Busy,
            UserStatus::Offline => Status::Offline,
            UserStatus::Active | UserStatus::Other(_) => Status::Online,
        }
    }
}

/// Why a sign-in or friends call failed, as the UI tells the user. State holds this,
/// never text: the UI translates it when it renders, so a language switch re-translates
/// it. The engine maps its own errors onto it; the web demo builds it directly.
#[derive(Clone, PartialEq, Debug)]
pub enum AppError {
    /// VRChat's own message; empty means use ours.
    InvalidCredentials(String),
    CodeRejected,
    UnsupportedTwoFactor,
    SessionExpired,
    StoreLocked,
    StoreFailed,
    Network,
    RateLimited,
    RetryAfter(u64),
    SessionChanged,
    /// VRChat's own message (English), shown after a translated prefix.
    Server(String),
    Unexpected,
    NoSession,
    /// The VRChat client couldn't start (detail is logged, not shown).
    ClientStart,
    /// The engine task failed.
    Internal,
}

#[derive(Clone, PartialEq, Debug)]
pub enum LivePlace {
    Instance {
        /// Full location string: equal for everyone in the same instance.
        key: String,
        world_id: String,
        instance_no: String,
        access: Access,
        region: Option<String>,
    },
    Private,
    Traveling,
    /// Active on the website or companion app, not in VRChat.
    Website,
    /// An offline friend; the demo may supply a preformatted last-seen label.
    Offline { last_seen: Option<String> },
}

impl LivePlace {
    pub fn from_location(loc: Location) -> Self {
        match loc {
            Location::Instance(i) => LivePlace::Instance {
                key: i.key,
                world_id: i.world_id,
                instance_no: i.instance_no,
                access: i.access,
                region: i.region,
            },
            Location::Private => LivePlace::Private,
            Location::Traveling => LivePlace::Traveling,
            // In the online list, "offline" means signed in on the website/app.
            Location::Offline => LivePlace::Website,
            Location::Unknown(raw) => {
                // Shape only: instance ids identify where someone is.
                tracing::warn!("unknown friend location shape ({} chars)", raw.len());
                LivePlace::Private
            }
        }
    }

    pub fn world_id(&self) -> Option<&str> {
        match self {
            LivePlace::Instance { world_id, .. } => Some(world_id),
            _ => None,
        }
    }
}

/// What `GET users/{id}` adds on top of the friends-list data.
#[derive(Clone, PartialEq, Debug)]
pub struct FullProfile {
    pub date_joined: Option<OffsetDateTime>,
    pub last_activity: Option<OffsetDateTime>,
    pub badges: Vec<BadgeInfo>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BadgeInfo {
    pub name: String,
    pub image_url: String,
}

/// Profile detail loading state. Kept across friends refreshes.
#[derive(Clone, PartialEq, Debug)]
pub enum Detail {
    NotLoaded,
    Loading,
    Ready { profile: FullProfile, fetched_at: OffsetDateTime },
    Failed(AppError),
}

#[derive(Clone, PartialEq, Debug)]
pub struct LivePerson {
    pub id: String,
    pub display_name: String,
    pub status: Status,
    pub status_description: String,
    pub thumb_url: Option<String>,
    /// Short platform label ("PC", "Android", "iOS"), empty when unknown.
    pub platform: String,
    /// Always false for live rows until favorites are fetched.
    pub favorite: bool,
    pub place: LivePlace,
    pub bio: String,
    pub bio_links: Vec<String>,
    pub pronouns: String,
    pub trust: TrustRank,
    pub last_login: Option<OffsetDateTime>,
    pub last_activity: Option<OffsetDateTime>,
    pub detail: Detail,
}

impl LivePerson {
    pub fn initials(&self) -> String {
        self.display_name.chars().take(2).collect::<String>().to_uppercase()
    }

    /// A row from `GET auth/user/friends`. `offline` is true for the offline pages,
    /// where the location field means nothing.
    pub fn from_friend(f: Friend, offline: bool) -> Self {
        LivePerson {
            place: if offline { LivePlace::Offline { last_seen: None } } else { LivePlace::from_location(f.location()) },
            thumb_url: f.thumb_url().map(str::to_string),
            platform: platform_label(&f.last_platform),
            status: if offline { Status::Offline } else { Status::from_user_status(&f.status) },
            trust: trust_rank(&f.tags),
            last_login: parse_timestamp(&f.last_login),
            last_activity: parse_timestamp(&f.last_activity),
            id: f.id,
            display_name: f.display_name,
            status_description: f.status_description,
            favorite: false,
            bio: f.bio,
            bio_links: f.bio_links,
            pronouns: f.pronouns,
            detail: Detail::NotLoaded,
        }
    }

    /// `GET users/{id}`: the person plus their full profile, fetched at `now`.
    pub fn from_user(u: User, now: OffsetDateTime) -> Self {
        let profile = FullProfile {
            date_joined: parse_timestamp(&u.date_joined),
            last_activity: parse_timestamp(&u.last_activity),
            badges: u.badges.iter().map(|b| BadgeInfo { name: b.badge_name.clone(), image_url: b.badge_image_url.clone() }).collect(),
        };
        LivePerson {
            place: LivePlace::from_location(Location::parse(&u.location)),
            thumb_url: u.thumb_url().map(str::to_string),
            platform: platform_label(&u.last_platform),
            status: Status::from_user_status(&u.status),
            trust: trust_rank(&u.tags),
            last_login: parse_timestamp(&u.last_login),
            last_activity: profile.last_activity,
            id: u.id,
            display_name: u.display_name,
            status_description: u.status_description,
            favorite: false,
            bio: u.bio,
            bio_links: u.bio_links,
            pronouns: u.pronouns,
            detail: Detail::Ready { profile, fetched_at: now },
        }
    }
}

/// VRChat's `last_platform` value as a short label.
pub fn platform_label(raw: &str) -> String {
    match raw {
        "standalonewindows" => "PC".into(),
        "android" => "Android".into(),
        "ios" => "iOS".into(),
        _ => String::new(),
    }
}

/// Result of one friends fetch.
#[derive(Clone, PartialEq, Debug)]
pub struct FriendsLoad {
    pub friends: Vec<LivePerson>,
    /// The online fetch succeeded, but new offline data is unavailable.
    pub offline_error: Option<AppError>,
    /// The page cap was hit: the list may be incomplete.
    pub truncated: bool,
}

/// Failure of any people or world fetch.
#[derive(Clone, PartialEq, Debug)]
pub enum FetchError {
    /// 401: the session is gone. The UI signs out and returns to Login.
    Expired,
    /// Anything else (network, 403, 5xx, 429 after backoff). Keep what's on screen.
    Other(AppError),
}

/// A world as instance headers and profiles need it.
#[derive(Clone, PartialEq, Debug)]
pub struct LiveWorld {
    pub id: String,
    pub name: String,
    pub thumb_url: Option<String>,
}

impl LiveWorld {
    pub fn from_world(w: World) -> Self {
        LiveWorld { thumb_url: w.thumb_url().map(str::to_string), id: w.id, name: w.name }
    }
}

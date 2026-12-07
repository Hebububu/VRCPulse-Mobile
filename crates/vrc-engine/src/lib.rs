//! VRCPulse runtime. Hosts call into it; it owns session state and talks to VRChat
//! through `vrc-client`. Platform services come in through the traits in [`ports`].

pub mod auth;
pub mod database;
pub mod friends;
pub mod global;
pub mod people;
pub mod ports;
pub mod settings;
pub mod social;

pub use auth::{AuthError, AuthSession, LoginStep, Resumed, SignedIn, SESSION_KEY};
pub use friends::{OnlineFriends, MAX_PAGES};
pub use people::MAX_WORLD_LOOKUPS;
pub use ports::{MemoryStore, SecureStore, StoreError};

/// Types hosts need without depending on the lower crates directly.
pub use vrc_client::{Password, SessionCookies, VrcClient, USER_AGENT};
pub use vrc_protocol::{Access, CurrentUser, Friend, Instance, Location, TwoFactorMethod, User, UserStatus, World};

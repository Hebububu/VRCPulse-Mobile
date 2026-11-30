//! VRChat API knowledge with no I/O: request builders (method, path, query, body) and
//! parsers that turn VRChat JSON into domain types. No tokio, no HTTP client, so it
//! builds and tests anywhere (including wasm).
//!
//! Every path is relative to `https://api.vrchat.cloud/api/1/`.

pub mod auth;
pub mod error;
pub mod friends;
pub mod image;
pub mod location;
pub mod request;
pub mod timestamp;
pub mod user;
pub mod world;

pub use auth::{LoginReply, TwoFactorMethod};
pub use friends::Friend;
pub use location::{Access, Instance, Location};
pub use request::{Method, Request};
pub use image::{classify, thumb_size, ImageShape};
pub use timestamp::{parse_timestamp, OffsetDateTime};
pub use user::{trust_rank, Badge, CurrentUser, TrustRank, User, UserStatus};
pub use world::World;

/// Base URL of the VRChat REST API, including the version prefix.
pub const API_BASE: &str = "https://api.vrchat.cloud/api/1/";

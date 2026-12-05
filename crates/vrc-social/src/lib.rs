//! Friend state for VRCPulse (TODOS step 6, eng review D2/D8/D11): people and presence,
//! the Friends tab grouping, lookup caches, and the [`Social`] service that owns them.
//! No I/O of its own, so it builds for wasm32 and the web preview runs the same code;
//! `vrc-engine` re-exports it as `vrc_engine::social` with a VRChat-backed source.

pub mod grouping;
pub mod lookup;
pub mod model;
pub mod roster;
pub mod service;

#[cfg(test)]
mod test_support;

pub use grouping::{group_people, Grouped, InstanceGroup};
pub use lookup::{pick_lookups, Entry, LookupCache, Refetch};
pub use model::{platform_label, AppError, BadgeInfo, Detail, FetchError, FriendsLoad, FullProfile, LivePerson, LivePlace, LiveWorld, Status};
pub use roster::{apply_roster_stage, needs_detail_fetch, LoadEffect, PeopleState, DETAIL_STALE_SECS};
pub use service::{BoxFuture, Host, Snapshot, Social, Source};
/// Hosts receive updates on this channel type.
pub use tokio::sync::watch;

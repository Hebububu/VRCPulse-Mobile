//! Everyone the app knows about, keyed by id, plus the roster order for the Friends tab
//! (eng review D1: one owner for people data), and the pure rules that change it.

use std::collections::{HashMap, HashSet};

use vrc_protocol::OffsetDateTime;

use crate::model::{AppError, Detail, FetchError, FriendsLoad, LivePerson, LivePlace};

/// A cached profile detail is refreshed in the background when opened after this long.
pub const DETAIL_STALE_SECS: i64 = 10 * 60;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct PeopleState {
    pub people: HashMap<String, LivePerson>,
    /// Friends in fetch order. `None` until the first successful fetch.
    pub roster: Option<Vec<String>>,
    /// Last fetch failed; the previous list (if any) stays on screen.
    pub error: Option<AppError>,
    pub offline_error: Option<AppError>,
    /// The page cap was hit and the list may be incomplete.
    pub truncated: bool,
    /// Ids VRChat says don't exist (404), so the profile shows "not found".
    pub missing: HashSet<String>,
}

impl PeopleState {
    /// World ids of everyone in the roster, in roster order (duplicates kept).
    pub fn roster_world_ids(&self) -> Vec<String> {
        let order = self.roster.as_deref().unwrap_or_default();
        order.iter().filter_map(|id| self.people.get(id)?.place.world_id().map(str::to_string)).collect()
    }
}

/// What the caller must do after a load was applied.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadEffect {
    /// The result belonged to another account (or a signed-out session): dropped.
    Ignored,
    Applied,
    /// 401: sign out.
    SessionExpired,
}

/// Applies one friends fetch to the state (eng review D9). `started_for` is the account
/// the fetch began for; `signed_in` and `owner` are the current account and the account
/// the state belongs to. A result that no longer matches both is dropped.
#[cfg(test)]
fn apply_friends_load(
    state: &mut PeopleState,
    result: Result<FriendsLoad, FetchError>,
    started_for: &str,
    signed_in: Option<&str>,
    owner: Option<&str>,
) -> LoadEffect {
    apply_roster_stage(state, result, started_for, signed_in, owner, false)
}

/// Like `apply_friends_load`, for one stage of a roster fetch. `offline_pending` is true
/// for the online stage, before the offline pages arrive: cached offline friends stay.
pub fn apply_roster_stage(
    state: &mut PeopleState,
    result: Result<FriendsLoad, FetchError>,
    started_for: &str,
    signed_in: Option<&str>,
    owner: Option<&str>,
    offline_pending: bool,
) -> LoadEffect {
    if signed_in != Some(started_for) || owner != Some(started_for) {
        return LoadEffect::Ignored;
    }
    match result {
        Ok(load) => {
            let previous_offline = state.roster.iter().flatten().filter(|id| {
                state.people.get(*id).is_some_and(|person| matches!(person.place, LivePlace::Offline { .. }))
            });
            let previous_offline: Vec<_> = if offline_pending || load.offline_error.is_some() {
                previous_offline.cloned().collect()
            } else {
                Vec::new()
            };
            let mut order = Vec::with_capacity(load.friends.len());
            for mut person in load.friends {
                order.push(person.id.clone());
                if let Some(old) = state.people.get(&person.id) {
                    person.detail = old.detail.clone();
                }
                state.people.insert(person.id.clone(), person);
            }
            order.extend(previous_offline.into_iter().filter(|id| {
                state.people.get(id).is_some_and(|person| matches!(person.place, LivePlace::Offline { .. }))
            }));
            state.roster = Some(order);
            state.truncated = load.truncated;
            state.error = None;
            state.offline_error = load.offline_error;
            LoadEffect::Applied
        }
        Err(FetchError::Expired) => {
            *state = PeopleState::default();
            LoadEffect::SessionExpired
        }
        Err(FetchError::Other(e)) => {
            state.error = Some(e);
            LoadEffect::Applied
        }
    }
}

/// Whether opening a profile should fetch `GET users/{id}`.
pub fn needs_detail_fetch(detail: &Detail, now: OffsetDateTime) -> bool {
    match detail {
        Detail::NotLoaded | Detail::Failed(_) => true,
        Detail::Loading => false,
        Detail::Ready { fetched_at, .. } => (now - *fetched_at).whole_seconds() >= DETAIL_STALE_SECS,
    }
}

/// Applies `GET users/{id}` to the state. The friends list is fresher for presence, so a
/// known person keeps their place and status. Returns the world to look up, if any.
pub fn apply_user(state: &mut PeopleState, id: String, result: Result<Option<LivePerson>, AppError>) -> Option<String> {
    match result {
        Ok(Some(mut loaded)) => {
            let world = loaded.place.world_id().map(str::to_string);
            if let Some(old) = state.people.get(&id) {
                loaded.place = old.place.clone();
                loaded.status = old.status;
                loaded.status_description = old.status_description.clone();
            }
            state.missing.remove(&id);
            state.people.insert(id, loaded);
            world
        }
        Ok(None) => {
            state.people.remove(&id);
            state.missing.insert(id);
            None
        }
        Err(e) => {
            if let Some(p) = state.people.get_mut(&id) {
                if !matches!(p.detail, Detail::Ready { .. }) {
                    p.detail = Detail::Failed(e);
                }
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FullProfile;
    use crate::test_support::{inst, person};
    use vrc_protocol::OffsetDateTime;

    fn load(people: Vec<LivePerson>, truncated: bool) -> Result<FriendsLoad, FetchError> {
        Ok(FriendsLoad { friends: people, offline_error: None, truncated })
    }

    fn ready() -> Detail {
        Detail::Ready {
            profile: FullProfile { date_joined: None, last_activity: None, badges: vec![] },
            fetched_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn ok_replaces_the_list_and_sets_truncated() {
        let mut s = PeopleState { error: Some(AppError::Network), ..Default::default() };
        let e = apply_friends_load(&mut s, load(vec![person("a", "A", LivePlace::Website), person("b", "B", inst("w:1"))], true), "me", Some("me"), Some("me"));
        assert_eq!(e, LoadEffect::Applied);
        assert_eq!(s.roster.as_deref(), Some(&["a".to_string(), "b".to_string()][..]));
        assert!(s.truncated);
        assert_eq!(s.error, None);
    }

    #[test]
    fn refresh_keeps_loaded_detail() {
        let mut s = PeopleState::default();
        let mut a = person("a", "A", LivePlace::Website);
        a.detail = ready();
        s.people.insert("a".into(), a);
        apply_friends_load(&mut s, load(vec![person("a", "A2", LivePlace::Private)], false), "me", Some("me"), Some("me"));
        let a = &s.people["a"];
        assert_eq!((a.display_name.as_str(), &a.place), ("A2", &LivePlace::Private));
        assert!(matches!(a.detail, Detail::Ready { .. }));
    }

    #[test]
    fn other_error_keeps_the_list() {
        let mut s = PeopleState::default();
        apply_friends_load(&mut s, load(vec![person("a", "A", LivePlace::Website)], false), "me", Some("me"), Some("me"));
        let e = apply_friends_load(&mut s, Err(FetchError::Other(AppError::RateLimited)), "me", Some("me"), Some("me"));
        assert_eq!(e, LoadEffect::Applied);
        assert_eq!(s.error, Some(AppError::RateLimited));
        assert_eq!(s.roster.as_ref().map(Vec::len), Some(1));
    }

    #[test]
    fn an_offline_failure_keeps_cached_offline_friends_but_updates_online_presence() {
        let mut state = PeopleState::default();
        let offline = LivePlace::Offline { last_seen: None };
        apply_friends_load(
            &mut state,
            load(vec![person("a", "A", offline.clone()), person("b", "B", offline)], false),
            "me",
            Some("me"),
            Some("me"),
        );

        apply_friends_load(
            &mut state,
            Ok(FriendsLoad {
                friends: vec![person("b", "B", LivePlace::Website)],
                offline_error: Some(AppError::Network),
                truncated: false,
            }),
            "me",
            Some("me"),
            Some("me"),
        );
        assert_eq!(state.roster.unwrap(), ["b", "a"]);
        assert_eq!(state.people["b"].place, LivePlace::Website);
        assert_eq!(state.offline_error, Some(AppError::Network));
    }

    #[test]
    fn online_stage_updates_the_list_without_dropping_cached_offline_friends() {
        let mut state = PeopleState::default();
        apply_friends_load(
            &mut state,
            load(vec![person("a", "A", LivePlace::Offline { last_seen: None })], false),
            "me", Some("me"), Some("me"),
        );

        let effect = apply_roster_stage(
            &mut state,
            load(vec![person("b", "B", LivePlace::Website)], false),
            "me", Some("me"), Some("me"), true,
        );
        assert_eq!(effect, LoadEffect::Applied);
        assert_eq!(state.roster.as_deref().unwrap(), ["b", "a"]);
        assert!(state.offline_error.is_none());
    }

    #[test]
    fn expired_clears_and_signs_out() {
        let mut s = PeopleState::default();
        apply_friends_load(&mut s, load(vec![person("a", "A", LivePlace::Website)], false), "me", Some("me"), Some("me"));
        let e = apply_friends_load(&mut s, Err(FetchError::Expired), "me", Some("me"), Some("me"));
        assert_eq!(e, LoadEffect::SessionExpired);
        assert_eq!(s, PeopleState::default());
    }

    #[test]
    fn results_for_another_account_are_dropped() {
        let fresh = || load(vec![person("a", "A", LivePlace::Website)], false);
        for (signed_in, owner) in [(Some("other"), Some("me")), (Some("me"), Some("other")), (None, Some("me")), (Some("me"), None)] {
            let mut s = PeopleState::default();
            assert_eq!(apply_friends_load(&mut s, fresh(), "me", signed_in, owner), LoadEffect::Ignored, "{signed_in:?} {owner:?}");
            assert_eq!(s, PeopleState::default());
        }
        let mut s = PeopleState::default();
        assert_eq!(apply_friends_load(&mut s, Err(FetchError::Expired), "me", Some("other"), Some("other")), LoadEffect::Ignored);
    }

    #[test]
    fn detail_fetch_rules() {
        let t0 = OffsetDateTime::UNIX_EPOCH;
        assert!(needs_detail_fetch(&Detail::NotLoaded, t0));
        assert!(needs_detail_fetch(&Detail::Failed(AppError::Network), t0));
        assert!(!needs_detail_fetch(&Detail::Loading, t0));
        assert!(!needs_detail_fetch(&ready(), t0 + time_secs(DETAIL_STALE_SECS - 1)));
        assert!(needs_detail_fetch(&ready(), t0 + time_secs(DETAIL_STALE_SECS)));
    }

    fn time_secs(s: i64) -> std::time::Duration {
        std::time::Duration::from_secs(s as u64)
    }
}

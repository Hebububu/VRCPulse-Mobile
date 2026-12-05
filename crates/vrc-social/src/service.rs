//! The owner of friend state (eng review D2). Hosts (the Dioxus app now, the Android
//! service later) call it and subscribe to its updates; they never keep their own copy.
//!
//! It has no I/O and no executor of its own: fetches go through a [`Source`] and run
//! on the host's spawner, so the same code runs on the engine runtime (native) and in
//! the browser (web preview with demo data).
//!
//! ```text
//!   host ── set_account / ensure_loaded / refresh / open_profile ──► Social
//!                                                                     │ spawn(fetch via Source)
//!   host ◄── updates (version bump) ◄── apply result to state ◄───────┘
//!        └── snapshot(): Arc-shared state, cheap to take
//! ```

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::watch;
use vrc_protocol::OffsetDateTime;

use crate::lookup::{Entry, LookupCache, Refetch};
use crate::model::{Detail, FetchError, FriendsLoad, LivePerson, LiveWorld};
use crate::roster::{apply_roster_stage, apply_user, needs_detail_fetch, LoadEffect, PeopleState};

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

/// Where friend data comes from: VRChat through the engine, or the web demo's mock data.
pub trait Source: Send + Sync + 'static {
    /// Online then offline friends. `on_online` gets the online stage as soon as it
    /// arrives, before the offline pages.
    fn friends_roster(&self, on_online: Box<dyn FnOnce(FriendsLoad) + Send>) -> BoxFuture<Result<FriendsLoad, FetchError>>;
    /// `GET users/{id}`; `Ok(None)` for a 404.
    fn user(&self, id: String) -> BoxFuture<Result<Option<LivePerson>, FetchError>>;
    /// One result per id that finished; ids missing from the result count as failed.
    fn worlds(&self, ids: Vec<String>) -> BoxFuture<Vec<(String, Result<LiveWorld, FetchError>)>>;
}

/// What the host provides: somewhere to run fetches, and the clock.
#[derive(Clone, Copy)]
pub struct Host {
    pub spawn: fn(BoxFuture<()>),
    pub now: fn() -> OffsetDateTime,
}

/// Everything a host shows, shared rather than copied.
#[derive(Clone, PartialEq, Debug)]
pub struct Snapshot {
    pub people: Arc<PeopleState>,
    /// A friends fetch is in flight; the refresh button is disabled meanwhile.
    pub loading: bool,
    pub worlds: Arc<HashMap<String, Entry<LiveWorld>>>,
    /// A fetch got 401: the host must sign out. Cleared when the account changes.
    pub session_expired: bool,
}

struct Inner {
    /// Profile id the state belongs to, so another account never sees it.
    account: Option<String>,
    people: Arc<PeopleState>,
    loading: bool,
    worlds: LookupCache<LiveWorld>,
    session_expired: bool,
}

pub struct Social {
    source: Arc<dyn Source>,
    host: Host,
    inner: Mutex<Inner>,
    updates: watch::Sender<u64>,
}

impl Social {
    pub fn new(source: Arc<dyn Source>, host: Host) -> Arc<Self> {
        Arc::new(Social {
            source,
            host,
            inner: Mutex::new(Inner {
                account: None,
                people: Arc::default(),
                loading: false,
                worlds: LookupCache::new(None),
                session_expired: false,
            }),
            updates: watch::Sender::new(0),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let inner = self.lock();
        Snapshot {
            people: inner.people.clone(),
            loading: inner.loading,
            worlds: inner.worlds.entries(),
            session_expired: inner.session_expired,
        }
    }

    /// Bumped on every change. Hosts take a [`snapshot`](Self::snapshot) when it moves;
    /// the watch channel keeps only the latest value, so bursts coalesce.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.updates.subscribe()
    }

    /// Tells the service who is signed in. A different account (or none) clears
    /// everything, and results of fetches started for the old account are dropped.
    pub fn set_account(&self, account: Option<String>) {
        let mut inner = self.lock();
        if inner.account == account {
            return;
        }
        inner.account = account;
        inner.people = Arc::default();
        inner.worlds.clear();
        inner.session_expired = false;
        drop(inner);
        self.changed();
    }

    /// Loads the list if it isn't loaded for the current account yet.
    pub fn ensure_loaded(self: &Arc<Self>) {
        let inner = self.lock();
        let idle = inner.people.roster.is_none() && inner.people.error.is_none();
        drop(inner);
        if idle {
            self.refresh(false);
        }
    }

    /// Refetches the roster. Ignored while a fetch is already running or when signed
    /// out. `manual` (refresh or retry button) also retries world lookups that failed.
    pub fn refresh(self: &Arc<Self>, manual: bool) {
        let mut inner = self.lock();
        if inner.loading {
            return;
        }
        let Some(started_for) = inner.account.clone() else {
            return;
        };
        inner.loading = true;
        drop(inner);
        self.changed();

        let this = self.clone();
        let online_published = Arc::new(AtomicBool::new(false));
        let on_online = {
            let (this, started_for, published) = (this.clone(), started_for.clone(), online_published.clone());
            Box::new(move |online| this.apply_stage(Ok(online), &started_for, true, manual, &published))
        };
        let fetch = self.source.friends_roster(on_online);
        (self.host.spawn)(Box::pin(async move {
            let result = fetch.await;
            this.lock().loading = false;
            this.apply_stage(result, &started_for, false, manual, &online_published);
        }));
    }

    fn apply_stage(
        self: &Arc<Self>,
        result: Result<FriendsLoad, FetchError>,
        started_for: &str,
        offline_pending: bool,
        manual: bool,
        online_published: &AtomicBool,
    ) {
        let mut inner = self.lock();
        let account = inner.account.clone();
        let effect = apply_roster_stage(
            Arc::make_mut(&mut inner.people),
            result,
            started_for,
            account.as_deref(),
            account.as_deref(),
            offline_pending,
        );
        let world_ids = match effect {
            LoadEffect::Applied => Some(inner.people.roster_world_ids()),
            LoadEffect::SessionExpired => {
                inner.session_expired = true;
                None
            }
            LoadEffect::Ignored => None,
        };
        drop(inner);
        self.changed();
        if let Some(ids) = world_ids {
            let retry_failed = manual && !online_published.load(Ordering::SeqCst);
            self.request_worlds(ids, Refetch { failed: retry_failed, force: false });
            if offline_pending {
                online_published.store(true, Ordering::SeqCst);
            }
        }
    }

    /// Fetches a profile's detail when it is missing, failed or stale. For an id the
    /// service doesn't know yet, the whole person is fetched.
    pub fn open_profile(self: &Arc<Self>, id: String) {
        let mut inner = self.lock();
        let Some(started_for) = inner.account.clone() else {
            return;
        };
        let detail = inner.people.people.get(&id).map(|p| p.detail.clone());
        let mut marked = false;
        match &detail {
            Some(d) if !needs_detail_fetch(d, (self.host.now)()) => return,
            Some(Detail::Ready { .. }) => {} // stale: refresh quietly, keep showing it
            Some(_) => {
                if let Some(p) = Arc::make_mut(&mut inner.people).people.get_mut(&id) {
                    p.detail = Detail::Loading;
                    marked = true;
                }
            }
            None => {}
        }
        drop(inner);
        if marked {
            self.changed();
        }

        let this = self.clone();
        let fetch = self.source.user(id.clone());
        (self.host.spawn)(Box::pin(async move {
            let result = fetch.await;
            let mut inner = this.lock();
            if inner.account.as_deref() != Some(started_for.as_str()) {
                return;
            }
            let world = match result {
                Err(FetchError::Expired) => {
                    inner.session_expired = true;
                    None
                }
                Ok(found) => apply_user(Arc::make_mut(&mut inner.people), id, Ok(found)),
                Err(FetchError::Other(e)) => apply_user(Arc::make_mut(&mut inner.people), id, Err(e)),
            };
            drop(inner);
            this.changed();
            if let Some(w) = world {
                this.request_worlds(vec![w], Refetch::default());
            }
        }));
    }

    /// Starts lookups for the worlds that need one.
    pub fn request_worlds(self: &Arc<Self>, candidates: Vec<String>, refetch: Refetch) {
        let mut inner = self.lock();
        let ids = inner.worlds.start(&candidates, refetch, (self.host.now)());
        if ids.is_empty() {
            return;
        }
        let generation = inner.worlds.generation();
        drop(inner);
        self.changed();

        let this = self.clone();
        let fetch = self.source.worlds(ids.clone());
        (self.host.spawn)(Box::pin(async move {
            let results = fetch.await;
            let now = (this.host.now)();
            let mut inner = this.lock();
            if inner.worlds.generation() != generation {
                return;
            }
            let mut expired = false;
            for id in &ids {
                let world = match results.iter().find(|(rid, _)| rid == id).map(|(_, r)| r) {
                    Some(Ok(world)) => Some(world.clone()),
                    Some(Err(FetchError::Expired)) => {
                        expired = true;
                        None
                    }
                    // A lookup error, or an id the batch never answered.
                    Some(Err(FetchError::Other(_))) | None => None,
                };
                inner.worlds.finish(generation, id, world, now);
            }
            inner.session_expired |= expired;
            drop(inner);
            this.changed();
        }));
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // State stays consistent across a panic in a caller, so keep using it.
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn changed(&self) {
        self.updates.send_modify(|v| *v = v.wrapping_add(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AppError, LivePlace};
    use crate::test_support::{inst, person};
    use std::sync::Mutex as StdMutex;
    use std::task::{Context, Poll, Waker};

    /// Spawned futures wait here until the test runs them, so a test can act between
    /// a fetch starting and its result landing.
    static QUEUE: StdMutex<Vec<BoxFuture<()>>> = StdMutex::new(Vec::new());

    fn queue(f: BoxFuture<()>) {
        QUEUE.lock().unwrap().push(f);
    }

    /// Runs every queued future (and any they queue) to completion. Fake sources are
    /// always ready, so one poll finishes each.
    fn run_all() {
        loop {
            let next = QUEUE.lock().unwrap().pop();
            let Some(mut f) = next else { return };
            let mut cx = Context::from_waker(Waker::noop());
            assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(())));
        }
    }

    fn now() -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH
    }

    struct Fake {
        online: Vec<LivePerson>,
        roster: Result<FriendsLoad, FetchError>,
        user: Result<Option<LivePerson>, FetchError>,
        worlds_expired: bool,
    }

    impl Source for Fake {
        fn friends_roster(&self, on_online: Box<dyn FnOnce(FriendsLoad) + Send>) -> BoxFuture<Result<FriendsLoad, FetchError>> {
            let (online, roster) = (self.online.clone(), self.roster.clone());
            Box::pin(async move {
                if !online.is_empty() {
                    on_online(FriendsLoad { friends: online, offline_error: None, truncated: false });
                }
                roster
            })
        }
        fn user(&self, _id: String) -> BoxFuture<Result<Option<LivePerson>, FetchError>> {
            let user = self.user.clone();
            Box::pin(async move { user })
        }
        fn worlds(&self, ids: Vec<String>) -> BoxFuture<Vec<(String, Result<LiveWorld, FetchError>)>> {
            let expired = self.worlds_expired;
            Box::pin(async move {
                ids.into_iter()
                    .map(|id| {
                        let r = if expired { Err(FetchError::Expired) } else { Ok(LiveWorld { id: id.clone(), name: format!("{id} name"), thumb_url: None }) };
                        (id, r)
                    })
                    .collect()
            })
        }
    }

    fn fake(roster: Vec<LivePerson>) -> Fake {
        Fake {
            online: Vec::new(),
            roster: Ok(FriendsLoad { friends: roster, offline_error: None, truncated: false }),
            user: Ok(None),
            worlds_expired: false,
        }
    }

    fn social(source: Fake) -> Arc<Social> {
        Social::new(Arc::new(source), Host { spawn: queue, now })
    }

    // The tests share one queue, so they run one at a time.
    static SERIAL: StdMutex<()> = StdMutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        let guard = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        QUEUE.lock().unwrap().clear();
        guard
    }

    #[test]
    fn signed_out_does_nothing() {
        let _s = serial();
        let s = social(fake(vec![person("a", "A", LivePlace::Website)]));
        s.ensure_loaded();
        assert!(QUEUE.lock().unwrap().is_empty());
        assert!(!s.snapshot().loading);
    }

    #[test]
    fn refresh_loads_the_roster_and_its_worlds() {
        let _s = serial();
        let s = social(fake(vec![person("a", "A", inst("w:1")), person("b", "B", LivePlace::Website)]));
        s.set_account(Some("me".into()));
        s.ensure_loaded();
        assert!(s.snapshot().loading);
        s.refresh(true);
        assert_eq!(QUEUE.lock().unwrap().len(), 1, "a second refresh while loading is ignored");
        run_all();
        let snap = s.snapshot();
        assert!(!snap.loading);
        assert_eq!(snap.people.roster.as_deref().unwrap(), ["a", "b"]);
        assert_eq!(snap.worlds.get("w"), Some(&Entry::Ready(LiveWorld { id: "w".into(), name: "w name".into(), thumb_url: None })));
    }

    #[test]
    fn the_online_stage_shows_before_the_offline_pages() {
        let _s = serial();
        let mut src = fake(vec![person("a", "A", LivePlace::Website), person("z", "Z", LivePlace::Offline { last_seen: None })]);
        src.online = vec![person("a", "A", LivePlace::Website)];
        let s = social(src);
        s.set_account(Some("me".into()));
        let mut rx = s.subscribe();
        rx.mark_unchanged();
        s.refresh(false);
        run_all();
        assert!(rx.has_changed().unwrap());
        assert_eq!(s.snapshot().people.roster.as_deref().unwrap(), ["a", "z"]);
    }

    #[test]
    fn a_result_for_a_previous_account_is_dropped() {
        let _s = serial();
        let s = social(fake(vec![person("a", "A", LivePlace::Website)]));
        s.set_account(Some("me".into()));
        s.refresh(false);
        s.set_account(Some("other".into()));
        run_all();
        assert_eq!(s.snapshot().people.roster, None);
    }

    #[test]
    fn expiry_clears_the_list_and_tells_the_host_until_the_account_changes() {
        let _s = serial();
        let mut src = fake(vec![]);
        src.roster = Err(FetchError::Expired);
        let s = social(src);
        s.set_account(Some("me".into()));
        s.refresh(false);
        run_all();
        let snap = s.snapshot();
        assert!(snap.session_expired);
        assert_eq!(*snap.people, PeopleState::default());
        s.set_account(None);
        assert!(!s.snapshot().session_expired);
    }

    #[test]
    fn world_lookup_expiry_tells_the_host() {
        let _s = serial();
        let mut src = fake(vec![person("a", "A", inst("w:1"))]);
        src.worlds_expired = true;
        let s = social(src);
        s.set_account(Some("me".into()));
        s.refresh(false);
        run_all();
        let snap = s.snapshot();
        assert!(snap.session_expired);
        assert_eq!(snap.worlds.get("w"), Some(&Entry::Failed));
    }

    #[test]
    fn opening_a_profile_keeps_presence_from_the_list() {
        let _s = serial();
        let mut src = fake(vec![person("a", "A", inst("w:1"))]);
        let mut loaded = person("a", "A", LivePlace::Website);
        loaded.bio = "hi".into();
        loaded.detail = Detail::Ready {
            profile: crate::model::FullProfile { date_joined: None, last_activity: None, badges: vec![] },
            fetched_at: now(),
        };
        src.user = Ok(Some(loaded));
        let s = social(src);
        s.set_account(Some("me".into()));
        s.refresh(false);
        run_all();
        s.open_profile("a".into());
        assert_eq!(s.snapshot().people.people["a"].detail, Detail::Loading);
        run_all();
        let a = &s.snapshot().people.people["a"];
        assert_eq!((a.bio.as_str(), &a.place), ("hi", &inst("w:1")));
        s.open_profile("a".into());
        assert!(QUEUE.lock().unwrap().is_empty(), "a fresh detail isn't refetched");
    }

    #[test]
    fn a_missing_profile_and_a_failed_one() {
        let _s = serial();
        let s = social(fake(vec![]));
        s.set_account(Some("me".into()));
        s.open_profile("ghost".into());
        run_all();
        assert!(s.snapshot().people.missing.contains("ghost"));

        let mut src = fake(vec![person("a", "A", LivePlace::Website)]);
        src.user = Err(FetchError::Other(AppError::Network));
        let s = social(src);
        s.set_account(Some("me".into()));
        s.refresh(false);
        run_all();
        s.open_profile("a".into());
        run_all();
        assert_eq!(s.snapshot().people.people["a"].detail, Detail::Failed(AppError::Network));
    }
}

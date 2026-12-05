//! One cache for every "look this id up once" kind (eng review D8): worlds now,
//! instances, groups and avatars later. It decides what to fetch and records results;
//! the service runs the fetches. Per-kind concurrency is the fetcher's job (worlds: at
//! most 3 at a time in the engine).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use vrc_protocol::OffsetDateTime;

#[derive(Clone, PartialEq, Debug)]
pub enum Entry<V> {
    /// First lookup in flight; nothing to show yet.
    Loading,
    Ready(V),
    Failed,
}

/// Which of `candidates` to look up: ids not in the map yet, plus failed ones when
/// `include_failed` (a manual refresh). Each id at most once, in first-seen order.
pub fn pick_lookups<V>(map: &HashMap<String, Entry<V>>, candidates: &[String], include_failed: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in candidates {
        if id.is_empty() || out.contains(id) {
            continue;
        }
        match map.get(id) {
            None => out.push(id.clone()),
            Some(Entry::Failed) if include_failed => out.push(id.clone()),
            Some(_) => {}
        }
    }
    out
}

/// How hard a request should try.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Refetch {
    /// Retry ids whose last lookup failed (manual refresh).
    pub failed: bool,
    /// Look up ready ids again too (an explicit refresh of one item).
    pub force: bool,
}

#[derive(Clone, Debug)]
pub struct LookupCache<V> {
    /// Shared with snapshots; cloned only when changed while a snapshot holds it.
    entries: Arc<HashMap<String, Entry<V>>>,
    fetched_at: HashMap<String, OffsetDateTime>,
    /// Ready ids being looked up again; they keep showing the old value meanwhile.
    refreshing: HashSet<String>,
    /// Bumped by `clear`, so lookups started for an earlier account are dropped.
    generation: u64,
    /// Ready entries older than this are looked up again when requested.
    max_age: Option<Duration>,
}

impl<V: Clone> LookupCache<V> {
    pub fn new(max_age: Option<Duration>) -> Self {
        LookupCache { entries: Arc::default(), fetched_at: HashMap::new(), refreshing: HashSet::new(), generation: 0, max_age }
    }

    pub fn entries(&self) -> Arc<HashMap<String, Entry<V>>> {
        self.entries.clone()
    }

    pub fn get(&self, id: &str) -> Option<&V> {
        match self.entries.get(id) {
            Some(Entry::Ready(v)) => Some(v),
            _ => None,
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn clear(&mut self) {
        self.entries = Arc::default();
        self.fetched_at.clear();
        self.refreshing.clear();
        self.generation += 1;
    }

    /// Picks the ids to look up and marks them in flight. Absent ids show `Loading`;
    /// ready ones being refreshed keep their value.
    pub fn start(&mut self, candidates: &[String], refetch: Refetch, now: OffsetDateTime) -> Vec<String> {
        let mut ids = pick_lookups(&self.entries, candidates, refetch.failed || refetch.force);
        for id in candidates {
            if id.is_empty() || ids.contains(id) || self.refreshing.contains(id) {
                continue;
            }
            if matches!(self.entries.get(id), Some(Entry::Ready(_))) && (refetch.force || self.expired(id, now)) {
                ids.push(id.clone());
            }
        }
        if ids.is_empty() {
            return ids;
        }
        let entries = Arc::make_mut(&mut self.entries);
        for id in &ids {
            if matches!(entries.get(id), Some(Entry::Ready(_))) {
                self.refreshing.insert(id.clone());
            } else {
                entries.insert(id.clone(), Entry::Loading);
            }
        }
        ids
    }

    /// Records one result for a lookup started in `generation`. A failed refresh keeps
    /// the old value. Returns false when the result was dropped (cache cleared since).
    pub fn finish(&mut self, generation: u64, id: &str, result: Option<V>, now: OffsetDateTime) -> bool {
        if generation != self.generation {
            return false;
        }
        let was_refresh = self.refreshing.remove(id);
        let entries = Arc::make_mut(&mut self.entries);
        match result {
            Some(v) => {
                entries.insert(id.to_string(), Entry::Ready(v));
                self.fetched_at.insert(id.to_string(), now);
            }
            None if was_refresh => {}
            None => {
                entries.insert(id.to_string(), Entry::Failed);
            }
        }
        true
    }

    fn expired(&self, id: &str, now: OffsetDateTime) -> bool {
        match (self.max_age, self.fetched_at.get(id)) {
            (Some(max), Some(at)) => now - *at >= max,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LiveWorld;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn picks_absent_worlds_once() {
        let mut map = HashMap::new();
        map.insert("w_ready".to_string(), Entry::Ready(LiveWorld { id: "w_ready".into(), name: "R".into(), thumb_url: None }));
        map.insert("w_loading".to_string(), Entry::Loading);
        map.insert("w_failed".to_string(), Entry::Failed);
        let cands = ids(&["w_new", "w_ready", "w_new", "w_loading", "w_failed", "", "w_two"]);
        assert_eq!(pick_lookups(&map, &cands, false), ids(&["w_new", "w_two"]));
        assert_eq!(pick_lookups(&map, &cands, true), ids(&["w_new", "w_failed", "w_two"]), "manual refresh retries failed");
    }

    const T0: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

    #[test]
    fn in_flight_ids_are_not_started_twice() {
        let mut c = LookupCache::<u32>::new(None);
        assert_eq!(c.start(&ids(&["a", "b"]), Refetch::default(), T0), ids(&["a", "b"]));
        assert_eq!(c.entries().get("a"), Some(&Entry::Loading));
        assert!(c.start(&ids(&["a", "b"]), Refetch { failed: true, force: false }, T0).is_empty());
    }

    #[test]
    fn failures_retry_only_when_asked() {
        let mut c = LookupCache::<u32>::new(None);
        let g = c.generation();
        c.start(&ids(&["a"]), Refetch::default(), T0);
        assert!(c.finish(g, "a", None, T0));
        assert_eq!(c.entries().get("a"), Some(&Entry::Failed));
        assert!(c.start(&ids(&["a"]), Refetch::default(), T0).is_empty());
        assert_eq!(c.start(&ids(&["a"]), Refetch { failed: true, force: false }, T0), ids(&["a"]));
    }

    #[test]
    fn forced_refresh_keeps_the_value_and_a_failed_refresh_keeps_it_too() {
        let mut c = LookupCache::new(None);
        let g = c.generation();
        c.start(&ids(&["a"]), Refetch::default(), T0);
        c.finish(g, "a", Some(1), T0);
        assert!(c.start(&ids(&["a"]), Refetch { failed: true, force: false }, T0).is_empty(), "ready ids aren't refetched by default");
        assert_eq!(c.start(&ids(&["a"]), Refetch { failed: false, force: true }, T0), ids(&["a"]));
        assert_eq!(c.get("a"), Some(&1), "still shown while refreshing");
        assert!(c.start(&ids(&["a"]), Refetch { failed: false, force: true }, T0).is_empty(), "refresh already in flight");
        c.finish(g, "a", None, T0);
        assert_eq!(c.get("a"), Some(&1));
        c.start(&ids(&["a"]), Refetch { failed: false, force: true }, T0);
        c.finish(g, "a", Some(2), T0);
        assert_eq!(c.get("a"), Some(&2));
    }

    #[test]
    fn entries_expire_after_max_age() {
        let mut c = LookupCache::new(Some(Duration::from_secs(60)));
        let g = c.generation();
        c.start(&ids(&["a"]), Refetch::default(), T0);
        c.finish(g, "a", Some(1), T0);
        assert!(c.start(&ids(&["a"]), Refetch::default(), T0 + Duration::from_secs(59)).is_empty());
        assert_eq!(c.start(&ids(&["a"]), Refetch::default(), T0 + Duration::from_secs(60)), ids(&["a"]));
    }

    #[test]
    fn results_from_before_a_clear_are_dropped() {
        let mut c = LookupCache::new(None);
        let g = c.generation();
        c.start(&ids(&["a"]), Refetch::default(), T0);
        c.clear();
        assert!(!c.finish(g, "a", Some(1), T0));
        assert!(c.entries().is_empty());
    }
}

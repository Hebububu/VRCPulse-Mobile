//! World names and pictures for instance headers and profiles, looked up once per
//! session (`GET worlds/{id}`, at most 3 at a time in the engine).

use std::collections::HashMap;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::auth::{backend, Auth};
use crate::live_friends::{FetchError, LiveWorld};

#[derive(Clone, PartialEq, Debug)]
pub enum WorldEntry {
    Loading,
    Ready(LiveWorld),
    Failed,
}

/// Which of `candidates` to look up: ids not in the map yet, plus failed ones when
/// `include_failed` (a manual refresh). Each id at most once, in first-seen order.
pub fn pick_lookups(map: &HashMap<String, WorldEntry>, candidates: &[String], include_failed: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in candidates {
        if id.is_empty() || out.contains(id) {
            continue;
        }
        match map.get(id) {
            None => out.push(id.clone()),
            Some(WorldEntry::Failed) if include_failed => out.push(id.clone()),
            Some(_) => {}
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
pub struct WorldsStore {
    pub map: Signal<HashMap<String, WorldEntry>>,
    /// Bumped by `clear`, so lookups started for an earlier account are dropped.
    generation: Signal<u64>,
}

impl WorldsStore {
    pub fn get(&self, id: &str) -> Option<LiveWorld> {
        match self.map.read().get(id) {
            Some(WorldEntry::Ready(w)) => Some(w.clone()),
            _ => None,
        }
    }

    pub fn clear(mut self) {
        self.map.set(HashMap::new());
        *self.generation.write() += 1;
    }

    /// Starts lookups for the worlds that need one (see [`pick_lookups`]).
    pub fn request(self, auth: Auth, candidates: Vec<String>, include_failed: bool) {
        let (mut map, generation) = (self.map, self.generation);
        let ids = pick_lookups(&map.peek(), &candidates, include_failed);
        if ids.is_empty() {
            return;
        }
        {
            let mut m = map.write();
            for id in &ids {
                m.insert(id.clone(), WorldEntry::Loading);
            }
        }
        let started = *generation.peek();
        spawn_forever(async move {
            let results = backend::worlds(ids.clone()).await;
            if *generation.peek() != started {
                return;
            }
            let mut expired = false;
            let mut m = map.write();
            for id in &ids {
                let entry = match results.iter().find(|(rid, _)| rid == id).map(|(_, r)| r) {
                    Some(Ok(world)) => WorldEntry::Ready(world.clone()),
                    Some(Err(FetchError::Expired)) => {
                        expired = true;
                        WorldEntry::Failed
                    }
                    // A lookup error, or an id the batch never answered.
                    Some(Err(FetchError::Other(_))) | None => WorldEntry::Failed,
                };
                m.insert(id.clone(), entry);
            }
            drop(m);
            if expired {
                auth.session_expired();
            }
        });
    }
}

/// Call once in `App`, before `use_people_provider`.
pub fn use_worlds_provider() -> WorldsStore {
    use_context_provider(|| WorldsStore {
        map: Signal::new_in_scope(HashMap::new(), ScopeId::ROOT),
        generation: Signal::new_in_scope(0, ScopeId::ROOT),
    })
}

pub fn use_worlds() -> WorldsStore {
    use_context::<WorldsStore>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn picks_absent_worlds_once() {
        let mut map = HashMap::new();
        map.insert("w_ready".to_string(), WorldEntry::Ready(LiveWorld { id: "w_ready".into(), name: "R".into(), thumb_url: None }));
        map.insert("w_loading".to_string(), WorldEntry::Loading);
        map.insert("w_failed".to_string(), WorldEntry::Failed);
        let cands = ids(&["w_new", "w_ready", "w_new", "w_loading", "w_failed", "", "w_two"]);
        assert_eq!(pick_lookups(&map, &cands, false), ids(&["w_new", "w_two"]));
        assert_eq!(pick_lookups(&map, &cands, true), ids(&["w_new", "w_failed", "w_two"]), "manual refresh retries failed");
    }
}

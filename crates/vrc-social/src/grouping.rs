//! The Friends tab's sections, built from the roster (eng review D9: pure functions).

use std::collections::HashMap;

use crate::model::{LivePerson, LivePlace};

/// One instance section on the Friends tab.
#[derive(Clone, PartialEq, Debug)]
pub struct InstanceGroup {
    pub key: String,
    /// The first member's place; every member shares the same key.
    pub place: LivePlace,
    pub members: Vec<LivePerson>,
}

/// The Friends tab's sections, in display order.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Grouped {
    pub instances: Vec<InstanceGroup>,
    pub elsewhere: Vec<LivePerson>,
    pub website: Vec<LivePerson>,
    pub offline: Vec<LivePerson>,
    /// Everyone in the list who isn't offline, before the search filter.
    pub online_count: usize,
    /// How many people the search filter kept.
    pub shown: usize,
}

/// Groups the online list for display: friends in the same visible instance together
/// (first-seen order), then private/traveling, website, offline. `query` filters by
/// display name, case-insensitively. Ids missing from `people` are skipped.
pub fn group_people(people: &HashMap<String, LivePerson>, order: &[String], query: &str) -> Grouped {
    let q = query.trim().to_lowercase();
    let mut out = Grouped::default();
    for person in order.iter().filter_map(|id| people.get(id)) {
        if !matches!(person.place, LivePlace::Offline { .. }) {
            out.online_count += 1;
        }
        if !q.is_empty() && !person.display_name.to_lowercase().contains(&q) {
            continue;
        }
        out.shown += 1;
        let p = person.clone();
        match &person.place {
            LivePlace::Instance { key, .. } => match out.instances.iter_mut().find(|g| &g.key == key) {
                Some(group) => group.members.push(p),
                None => out.instances.push(InstanceGroup { key: key.clone(), place: person.place.clone(), members: vec![p] }),
            },
            LivePlace::Private | LivePlace::Traveling => out.elsewhere.push(p),
            LivePlace::Website => out.website.push(p),
            LivePlace::Offline { .. } => out.offline.push(p),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{inst, person};
    use vrc_protocol::Location;

    fn map(people: &[LivePerson]) -> (HashMap<String, LivePerson>, Vec<String>) {
        (people.iter().map(|p| (p.id.clone(), p.clone())).collect(), people.iter().map(|p| p.id.clone()).collect())
    }

    fn names(people: &[LivePerson]) -> Vec<&str> {
        people.iter().map(|p| p.display_name.as_str()).collect()
    }

    #[test]
    fn groups_by_instance_in_first_seen_order() {
        let (people, order) = map(&[
            person("1", "Ari", inst("wrld_a:1")),
            person("2", "Bo", LivePlace::Website),
            person("3", "Cy", inst("wrld_b:2")),
            person("4", "Di", inst("wrld_a:1")),
            person("5", "Ed", LivePlace::Private),
            person("6", "Fy", LivePlace::Traveling),
            person("7", "Gu", LivePlace::Offline { last_seen: None }),
        ]);
        let g = group_people(&people, &order, "");
        assert_eq!(g.instances.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(), ["wrld_a:1", "wrld_b:2"]);
        assert_eq!(names(&g.instances[0].members), ["Ari", "Di"]);
        assert_eq!(names(&g.elsewhere), ["Ed", "Fy"]);
        assert_eq!(names(&g.website), ["Bo"]);
        assert_eq!(names(&g.offline), ["Gu"]);
        assert_eq!((g.online_count, g.shown), (6, 7));
    }

    #[test]
    fn search_filters_by_name_but_counts_everyone_online() {
        let (people, order) =
            map(&[person("1", "Alice", inst("wrld_a:1")), person("2", "Bob", inst("wrld_a:1")), person("3", "alina", LivePlace::Website)]);
        let g = group_people(&people, &order, "  ALI ");
        assert_eq!(names(&g.instances[0].members), ["Alice"]);
        assert_eq!(names(&g.website), ["alina"]);
        assert_eq!((g.online_count, g.shown), (3, 2));
        let none = group_people(&people, &order, "zzz");
        assert_eq!((none.online_count, none.shown), (3, 0));
        assert!(none.instances.is_empty());
    }

    #[test]
    fn skips_ids_without_a_person() {
        let (people, mut order) = map(&[person("1", "Ari", LivePlace::Website)]);
        order.insert(0, "ghost".into());
        let g = group_people(&people, &order, "");
        assert_eq!((g.online_count, g.shown), (1, 1));
    }

    #[test]
    fn website_and_unknown_locations() {
        assert_eq!(LivePlace::from_location(Location::parse("offline")), LivePlace::Website);
        assert_eq!(LivePlace::from_location(Location::parse("???")), LivePlace::Private);
    }
}

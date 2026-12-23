//! Compare selection and scheduling against small, direct enumerations.
use crate::{
    conflict_pairs::conflict_pairs, cycle_members::cycle_members, last_revision::last_revision,
    latest_by_key::latest_by_key, lower_bound::lower_bound, merge_ranges::merge_ranges,
    occupancy_profile::occupancy_profile, peak_occupancy::peak_occupancy,
    strong_components::strong_components, top_k::top_k,
};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn equal_revisions_follow_the_selected_tie_policy() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[(u8, u8); 12]>()
        .for_each(|rows| {
            let records: Vec<_> = rows
                .iter()
                .enumerate()
                .map(|(i, (id, v))| (id % 4, v % 3, i))
                .collect();
            let earliest = latest_by_key(&records, |r| r.0, |r| r.1);
            let latest = last_revision(&records, |r| r.0, |r| r.1);
            for key in 0..4 {
                let matches = records.iter().filter(|r| r.0 == key);
                assert_eq!(
                    earliest.get(&key).copied(),
                    matches.clone().rev().max_by_key(|r| r.1)
                );
                assert_eq!(latest.get(&key).copied(), matches.max_by_key(|r| r.1));
            }
        });
}

#[test]
fn ranked_ties_keep_input_order_and_bounds_find_first_match() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<([u8; 12], u8)>()
        .for_each(|&(mut scores, limit)| {
            let entries: Vec<_> = scores.iter().enumerate().collect();
            let count = usize::from(limit % 14);
            let ranked = top_k(&entries, count, |e| *e.1);
            let mut expected: Vec<_> = entries.iter().collect();
            expected.sort_unstable_by_key(|&&(i, score)| (std::cmp::Reverse(*score), i));
            expected.truncate(count);
            assert_eq!(ranked, expected);
            scores.sort_unstable();
            assert_eq!(
                lower_bound(&scores, &limit),
                Ok(scores.iter().filter(|&&s| s < limit).count())
            );
        });
}

#[test]
fn booking_peaks_and_conflicts_match_a_minute_by_minute_ledger() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[(u8, u8); 8]>()
        .for_each(|pairs| {
            let slots = pairs.map(|(a, b)| {
                let (a, b) = (u64::from(a % 17), u64::from(b % 17));
                a.min(b)..a.max(b)
            });
            let clipped =
                crate::clip_intervals::clip_intervals(&slots, 4..12).expect("valid bounds");
            for minute in 0..16 {
                let expected = slots
                    .iter()
                    .filter(|r| r.contains(&minute) && (4..12).contains(&minute))
                    .count();
                assert_eq!(
                    clipped.iter().filter(|r| r.contains(&minute)).count(),
                    expected
                );
            }
            let merged = merge_ranges(&slots).expect("ordered endpoints");
            let levels = occupancy_profile(&slots, 0..16).expect("ordered endpoints");
            let (peak, spans) = peak_occupancy(&slots, 0..16).expect("ordered endpoints");
            let mut conflicts = BTreeSet::new();
            let mut max_active = 0;
            for minute in 0..16 {
                let active: Vec<_> = slots
                    .iter()
                    .enumerate()
                    .filter_map(|(id, slot)| slot.contains(&minute).then_some(id))
                    .collect();
                max_active = max_active.max(active.len());
                assert_eq!(
                    merged.iter().any(|r| r.contains(&minute)),
                    !active.is_empty()
                );
                assert_eq!(
                    levels
                        .iter()
                        .find(|s| s.span.contains(&minute))
                        .map(|s| s.active),
                    Some(active.len())
                );
                assert_eq!(
                    spans.iter().any(|r| r.contains(&minute)),
                    peak > 0 && active.len() == peak
                );
                for &a in &active {
                    for &b in &active {
                        if a < b {
                            conflicts.insert((a, b));
                        }
                    }
                }
            }
            assert_eq!(peak, max_active);
            assert_eq!(
                conflict_pairs(&slots).expect("valid spans"),
                conflicts.into_iter().collect::<Vec<_>>()
            );
        });
}

#[test]
fn cycles_and_groups_match_transitive_reachability() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 5]>()
        .for_each(|masks| {
            let mut reach = [[false; 5]; 5];
            let mut edges = BTreeMap::new();
            for (i, row) in reach.iter_mut().enumerate() {
                let mut next = BTreeSet::new();
                for (j, cell) in row.iter_mut().enumerate() {
                    *cell = masks[i] & (1 << j) != 0;
                    if *cell {
                        next.insert(j);
                    }
                }
                edges.insert(i, next);
            }
            let reverse = crate::reverse_dependencies::reverse_dependencies(&edges);
            for (&id, neighbors) in &edges {
                for &other in edges.keys() {
                    assert_eq!(reverse[&other].contains(&id), neighbors.contains(&other));
                }
            }
            for k in 0..5 {
                for i in 0..5 {
                    for j in 0..5 {
                        reach[i][j] |= reach[i][k] && reach[k][j];
                    }
                }
            }
            let cycles = cycle_members(&edges);
            let groups = strong_components(&edges);
            for i in 0..5 {
                assert_eq!(cycles.contains(&i), reach[i][i]);
                assert_eq!(groups.iter().filter(|g| g.contains(&i)).count(), 1);
                for j in 0..5 {
                    assert_eq!(
                        groups.iter().any(|g| g.contains(&i) && g.contains(&j)),
                        i == j || reach[i][j] && reach[j][i]
                    );
                }
            }
        });
}

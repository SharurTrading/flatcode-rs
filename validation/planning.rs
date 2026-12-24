//! Compare composed plans with direct execution on small schedules.
use crate::{
    capacity_calendar::{CapacityCalendar, CapacityError, Peak},
    change_schedule::change_schedule,
    rebuild_plan::rebuild_plan,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU64,
};

#[test]
fn a_change_rebuilds_only_consumers_and_reuses_cached_inputs() {
    bolero::check!()
        .with_iterations(2048)
        .with_type::<([u8; 6], [u8; 6], u8)>()
        .for_each(|&(masks, costs, selected)| {
            let graph: BTreeMap<_, BTreeSet<_>> = masks
                .iter()
                .enumerate()
                .map(|(id, mask)| (id, (0..id).filter(|n| mask & (1 << n) != 0).collect()))
                .collect();
            let durations: BTreeMap<_, _> = costs.into_iter().map(u64::from).enumerate().collect();
            let changes: BTreeSet<_> = (0..6).filter(|n| selected & (1 << n) != 0).collect();
            let schedule = change_schedule(&graph, &durations, &changes)
                .expect("acyclic tasks with short durations");
            let layers =
                rebuild_plan(&graph, changes.iter().copied()).expect("declared prerequisites");
            assert_eq!(schedule.layers, layers);

            // Enumerate every path starting at a changed task, including one-node paths.
            let paths: Vec<_> = (1_u8..64)
                .map(|bits| (0..6).filter(|n| bits & (1 << n) != 0).collect::<Vec<_>>())
                .filter(|path| {
                    changes.contains(&path[0])
                        && path.windows(2).all(|p| graph[&p[1]].contains(&p[0]))
                })
                .collect();
            let cost = |path: &Vec<usize>| path.iter().map(|n| durations[n]).sum::<u64>();
            let finish = paths.iter().map(cost).max().unwrap_or(0);
            assert_eq!(schedule.finish, finish);
            let mut expected = Vec::<Vec<usize>>::new();
            for task in 0..6 {
                let ending = paths.iter().filter(|p| p.last() == Some(&task));
                let Some(depth) = ending.clone().map(Vec::len).max() else {
                    assert!(!schedule.times.contains_key(&task));
                    continue;
                };
                let layer = depth.checked_sub(1).expect("nonempty path");
                if expected.len() < depth {
                    expected.resize_with(depth, Vec::new);
                }
                expected[layer].push(task);
                let time = schedule.times[&task];
                assert_eq!(time.finish, ending.map(cost).max().expect("affected"));
                assert_eq!(time.start.checked_add(durations[&task]), Some(time.finish));
                let longest = paths
                    .iter()
                    .filter(|p| p.contains(&task))
                    .map(cost)
                    .max()
                    .expect("affected");
                assert_eq!(longest.checked_add(time.slack), Some(finish));
            }
            assert_eq!(layers, expected);
        });
}

#[test]
fn shared_slots_respect_both_pools_even_after_a_rejected_update() {
    bolero::check!()
        .with_iterations(2048)
        .with_type::<([(u8, u8, u8); 8], u8, u8, u8)>()
        .for_each(|&(rows, duration, step, limit)| {
            let window = 3_u64..19;
            let mut calendar = CapacityCalendar::new(window.clone()).expect("nonempty window");
            let mut free = [true; 19];
            for (pool, bookings) in rows.as_chunks::<4>().0.iter().enumerate() {
                let bookings = bookings
                    .iter()
                    .map(|&(a, b, q)| {
                        let (a, b) = (u64::from(a % 22), u64::from(b % 22));
                        (a.min(b)..a.max(b), u64::from(q % 4))
                    })
                    .collect::<Vec<_>>();
                let used = |t: &u64| {
                    bookings
                        .iter()
                        .filter(|(range, _)| range.contains(t))
                        .map(|(_, q)| q)
                        .sum::<u64>()
                };
                let capacity = [12, 14][pool];
                let demand = [7, 10][pool];
                let units = window.clone().map(|t| used(&t)).max().expect("nonempty");
                let at = window
                    .clone()
                    .find(|t| used(t) == units)
                    .expect("peak exists");
                assert_eq!(
                    calendar.include(capacity, demand, bookings.clone()),
                    Ok(Peak { units, at })
                );
                for t in window.clone() {
                    free[usize::try_from(t).expect("small tick")] &=
                        used(&t).saturating_add(demand) <= capacity;
                }
            }
            assert_eq!(
                calendar.include(1, 1, [(4..10, 1), (21..22, 2)]),
                Err(CapacityError::Exceeded(21))
            );
            let width = u64::from(duration % 6).saturating_add(1);
            let grid = u64::from(step % 5).saturating_add(1);
            let limit = usize::from(limit % 8);
            let result = calendar
                .openings(
                    NonZeroU64::new(width).expect("positive"),
                    NonZeroU64::new(grid).expect("positive"),
                    limit,
                )
                .expect("the calendar stores only valid ranges");
            let available =
                |t: u64| window.contains(&t) && free[usize::try_from(t).expect("small tick")];
            assert!(
                result
                    .gaps
                    .iter()
                    .cloned()
                    .flatten()
                    .eq(window.clone().filter(|&t| available(t)))
            );
            assert!(result.gaps.windows(2).all(|g| g[0].end < g[1].start));
            let expected = window
                .clone()
                .filter(|t| t.is_multiple_of(grid))
                .map(|t| t..t.saturating_add(width))
                .filter(|slot| slot.clone().all(available))
                .take(limit)
                .collect::<Vec<_>>();
            assert_eq!(result.slots, expected);
        });
}

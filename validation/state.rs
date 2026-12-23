//! Compare evolving containers with small in-memory ledgers.
use crate::{
    batch_buffer::BatchBuffer, bounded_queue::BoundedQueue, record_index::RecordIndex,
    ring_buffer::RingBuffer,
};
use std::{
    collections::{BTreeMap, VecDeque},
    num::NonZeroUsize,
};

#[test]
fn replacing_and_removing_records_updates_every_search_page() {
    // Hand-ranked fixtures for "blue moon" include repetition and single-word matches.
    let documents = [
        ("", 0),
        ("unrelated", 0),
        ("Blue", 1),
        ("moon moon", 2),
        ("blue MOON", 3),
        ("blue moon moon", 4),
    ];
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[(u8, u8); 12]>()
        .for_each(|actions| {
            let mut index = RecordIndex::default();
            let mut records = BTreeMap::new();
            for &(id, action) in actions {
                let key = u64::from(id % 6);
                let choice = usize::from(action % 7);
                if let Some(&(text, rank)) = documents.get(choice) {
                    assert_eq!(index.replace(key, rank, text), records.insert(key, rank));
                } else {
                    assert_eq!(index.remove(key), records.remove(&key));
                }
                assert_eq!(index.get(key), records.get(&key));
            }
            let browse: Vec<_> = records.keys().copied().collect();
            let mut ranked: Vec<_> = browse
                .iter()
                .copied()
                .filter(|key| records[key] > 0)
                .collect();
            ranked.sort_by_key(|key| std::cmp::Reverse(records[key]));
            for (query, expected) in [(" ", browse), ("BLUE moon moon", ranked)] {
                for page in 0_usize..4 {
                    let items = expected
                        .iter()
                        .skip(page.saturating_mul(2))
                        .take(2)
                        .copied()
                        .collect();
                    assert_eq!(
                        index.page(query, page, NonZeroUsize::new(2).expect("two rows")),
                        (expected.len(), items)
                    );
                }
            }
        });
}

#[test]
fn full_queue_returns_the_new_item_while_history_evicts_the_oldest() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 24]>()
        .for_each(|actions| {
            let mut queue = BoundedQueue::new(3).expect("three slots");
            let mut ring = RingBuffer::new(3).expect("three slots");
            let mut pending = VecDeque::new();
            let mut history = VecDeque::new();
            for &value in actions {
                if value % 3 == 0 {
                    assert_eq!(queue.pop(), pending.pop_front());
                    assert_eq!(ring.pop(), history.pop_front());
                } else {
                    if pending.len() == 3 {
                        assert_eq!(queue.try_push(value).unwrap_err().into_item(), value);
                    } else {
                        queue.try_push(value).expect("free slot");
                        pending.push_back(value);
                    }
                    let evicted = if history.len() == 3 {
                        history.pop_front()
                    } else {
                        None
                    };
                    history.push_back(value);
                    assert_eq!(ring.push(value), evicted);
                }
                assert_eq!(queue.len(), pending.len());
                assert!(ring.iter().eq(history.iter()));
            }
            assert!(std::iter::from_fn(|| queue.pop()).eq(pending));
        });
}

#[test]
fn rejected_batch_arrivals_preserve_pending_items_and_their_deadline() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 16]>()
        .for_each(|ticks| {
            let mut buffer = BatchBuffer::new(4, 10).expect("positive limits");
            let mut pending = Vec::<u8>::new();
            let mut clock = 0;
            for &tick in ticks {
                let pushed = buffer.push(tick, u64::from(tick));
                if tick < clock {
                    assert_eq!(pushed.unwrap_err().into_item(), tick);
                } else {
                    clock = tick;
                    pending.push(tick);
                    let due = pending.len() == 4 || tick.saturating_sub(pending[0]) >= 10;
                    assert_eq!(
                        pushed.expect("clock advances"),
                        due.then(|| std::mem::take(&mut pending))
                    );
                }
                assert_eq!(buffer.len(), pending.len());
            }
            let flushed = buffer.poll(u64::MAX).expect("end of timeline");
            assert_eq!(flushed, (!pending.is_empty()).then_some(pending));
        });
}

//! Pair request starts and completions by unique identifiers.

use std::collections::BTreeMap;
/// Complete and pending requests.
#[derive(Debug, PartialEq, Eq)]
pub struct LatencyPairs<K> {
    /// Completed request durations, ordered by identifier.
    pub completed: BTreeMap<K, u64>,
    /// Request starts lacking completion.
    pub pending: BTreeMap<K, u64>,
}
/// Invalid request event pairing.
#[derive(Debug, PartialEq, Eq)]
pub enum LatencyPairError {
    /// Repeated start at original position.
    Start(usize),
    /// Completion without an unmatched start, including duplicate completion.
    Completion(usize),
    /// Completion timestamp precedes its start.
    Time(usize),
}
/// Computes durations for completed requests and reports pending starts.
///
/// # Errors
/// Rejects repeated starts, unmatched or repeated completion, and reversed time.
pub fn paired_latency<K: Ord + Clone>(
    starts: &[(K, u64)],
    completions: &[(K, u64)],
) -> Result<LatencyPairs<K>, LatencyPairError> {
    let mut pending = BTreeMap::new();
    for (position, (id, tick)) in starts.iter().enumerate() {
        if pending.insert(id.clone(), *tick).is_some() {
            return Err(LatencyPairError::Start(position));
        }
    }
    let mut completed = BTreeMap::new();
    for (position, (id, tick)) in completions.iter().enumerate() {
        let start = pending
            .remove(id)
            .ok_or(LatencyPairError::Completion(position))?;
        let duration = tick
            .checked_sub(start)
            .ok_or(LatencyPairError::Time(position))?;
        completed.insert(id.clone(), duration);
    }
    Ok(LatencyPairs { completed, pending })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_completed_ids_and_keeps_pending() {
        assert_eq!(
            paired_latency(&[(1, 2), (2, 5), (3, 7)], &[(2, 5), (1, 6)]),
            Ok(LatencyPairs {
                completed: BTreeMap::from([(1, 4), (2, 0)]),
                pending: BTreeMap::from([(3, 7)])
            })
        );
    }

    #[test]
    fn rejects_duplicate_and_orphan_completions() {
        assert_eq!(
            paired_latency(&[(1, 2)], &[(1, 3), (1, 4)]),
            Err(LatencyPairError::Completion(1))
        );
        assert_eq!(
            paired_latency(&[], &[(1, 3)]),
            Err(LatencyPairError::Completion(0))
        );
    }

    #[test]
    fn rejects_reversed_time_and_duplicate_start() {
        assert_eq!(
            paired_latency(&[(1, 2)], &[(1, 1)]),
            Err(LatencyPairError::Time(0))
        );
        assert_eq!(
            paired_latency(&[(1, 2), (1, 3)], &[]),
            Err(LatencyPairError::Start(1))
        );
    }
}

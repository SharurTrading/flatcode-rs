//! Track down keys until enough consecutive probes prove recovery.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// Invalid recovery tracker configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryConfigError {
    /// At least one successful probe must be required to recover.
    ZeroSuccessesToRecover,
    /// The probe interval must be positive.
    ZeroProbeInterval,
}

impl fmt::Display for RecoveryConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSuccessesToRecover => {
                formatter.write_str("successes to recover must be positive")
            }
            Self::ZeroProbeInterval => formatter.write_str("probe interval must be positive"),
        }
    }
}

impl std::error::Error for RecoveryConfigError {}

/// Recovery state of one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryState {
    /// The key was never marked down.
    Unknown,
    /// The key recovered after enough consecutive successful probes.
    Up,
    /// The key is down with no successful probes since the last failure.
    Down,
    /// The key is still down but accumulating successful probes.
    Probing {
        /// Consecutive successful probes recorded so far.
        successes: usize,
    },
}

#[derive(Debug, Clone, Copy)]
enum Entry {
    Up,
    Down {
        successes: usize,
        last_probe_or_down_tick: u64,
    },
}

impl Entry {
    fn state(self) -> RecoveryState {
        match self {
            Self::Up => RecoveryState::Up,
            Self::Down { successes: 0, .. } => RecoveryState::Down,
            Self::Down { successes, .. } => RecoveryState::Probing { successes },
        }
    }
}

/// Per-key down/probing/up state driven by caller-run probes.
///
/// A key becomes tracked when marked down. While down, a probe is due once
/// `probe_interval_ticks` have passed since it went down or since the last
/// recorded probe. Successful probes accumulate; reaching the configured
/// count marks the key up, where it stays until marked down again. A failed
/// probe resets the count to zero. Probes recorded for unknown or up keys
/// change nothing. Ticks come from one clock; a tick earlier than the last
/// recorded one counts as no time elapsed for due checks.
#[derive(Debug)]
pub struct RecoveryTracker<K: Eq + Hash + Clone> {
    successes_to_recover: usize,
    probe_interval_ticks: u64,
    entries: HashMap<K, Entry>,
}

impl<K: Eq + Hash + Clone> RecoveryTracker<K> {
    /// Creates a tracker requiring consecutive probe successes to recover.
    ///
    /// # Errors
    /// Returns an error if either the success count or probe interval is zero.
    pub fn new(
        successes_to_recover: usize,
        probe_interval_ticks: u64,
    ) -> Result<Self, RecoveryConfigError> {
        if successes_to_recover == 0 {
            return Err(RecoveryConfigError::ZeroSuccessesToRecover);
        }
        if probe_interval_ticks == 0 {
            return Err(RecoveryConfigError::ZeroProbeInterval);
        }
        Ok(Self {
            successes_to_recover,
            probe_interval_ticks,
            entries: HashMap::new(),
        })
    }

    /// Marks a key down at `now_tick`, resetting its probe progress.
    ///
    /// Re-marking an already down key restarts its probe interval.
    pub fn mark_down(&mut self, key: K, now_tick: u64) {
        self.entries.insert(
            key,
            Entry::Down {
                successes: 0,
                last_probe_or_down_tick: now_tick,
            },
        );
    }

    /// Reports whether a down or probing key is due for its next probe.
    #[must_use]
    pub fn probe_due(&self, key: &K, now_tick: u64) -> bool {
        match self.entries.get(key) {
            Some(&Entry::Down {
                last_probe_or_down_tick,
                ..
            }) => now_tick.saturating_sub(last_probe_or_down_tick) >= self.probe_interval_ticks,
            Some(&Entry::Up) | None => false,
        }
    }

    /// Records one probe outcome and returns the key's resulting state.
    ///
    /// The probe time is recorded either way, so the next probe is due one
    /// interval after `now_tick`.
    pub fn record_probe(&mut self, key: &K, success: bool, now_tick: u64) -> RecoveryState {
        let Some(entry) = self.entries.get_mut(key) else {
            return RecoveryState::Unknown;
        };
        if let &mut Entry::Down {
            ref mut successes,
            ref mut last_probe_or_down_tick,
        } = entry
        {
            *last_probe_or_down_tick = now_tick;
            if success {
                *successes = successes.saturating_add(1);
                if *successes >= self.successes_to_recover {
                    *entry = Entry::Up;
                }
            } else {
                *successes = 0;
            }
        }
        entry.state()
    }

    /// Returns the key's state; never-marked keys are `Unknown`, not up.
    #[must_use]
    pub fn state(&self, key: &K) -> RecoveryState {
        self.entries
            .get(key)
            .map_or(RecoveryState::Unknown, |entry| entry.state())
    }

    /// Returns every down or probing key, in unspecified order.
    #[must_use]
    pub fn down_keys(&self) -> Vec<K> {
        self.entries
            .iter()
            .filter(|(_, entry)| matches!(entry, Entry::Down { .. }))
            .map(|(key, _)| key.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracker() -> RecoveryTracker<&'static str> {
        RecoveryTracker::new(3, 10).expect("positive configuration")
    }

    #[test]
    fn zero_configuration_is_rejected() {
        assert!(matches!(
            RecoveryTracker::<&str>::new(0, 10),
            Err(RecoveryConfigError::ZeroSuccessesToRecover)
        ));
        assert!(matches!(
            RecoveryTracker::<&str>::new(3, 0),
            Err(RecoveryConfigError::ZeroProbeInterval)
        ));
    }

    #[test]
    fn unknown_key_is_not_up_and_never_due() {
        let mut recovery = tracker();
        assert_eq!(recovery.state(&"db"), RecoveryState::Unknown);
        assert!(!recovery.probe_due(&"db", 1_000));
        assert_eq!(
            recovery.record_probe(&"db", true, 1_000),
            RecoveryState::Unknown
        );
        assert_eq!(recovery.down_keys(), [] as [&str; 0]);
    }

    #[test]
    fn mark_down_starts_probe_interval() {
        let mut recovery = tracker();
        recovery.mark_down("db", 100);
        assert_eq!(recovery.state(&"db"), RecoveryState::Down);
        assert!(!recovery.probe_due(&"db", 109));
        assert!(recovery.probe_due(&"db", 110));
        assert!(!recovery.probe_due(&"db", 50));
    }

    #[test]
    fn successful_probes_accumulate_until_recovered() {
        let mut recovery = tracker();
        recovery.mark_down("db", 0);
        assert_eq!(
            recovery.record_probe(&"db", true, 10),
            RecoveryState::Probing { successes: 1 }
        );
        assert!(!recovery.probe_due(&"db", 19));
        assert_eq!(
            recovery.record_probe(&"db", true, 20),
            RecoveryState::Probing { successes: 2 }
        );
        assert_eq!(recovery.record_probe(&"db", true, 30), RecoveryState::Up);
        assert_eq!(recovery.state(&"db"), RecoveryState::Up);
        assert!(!recovery.probe_due(&"db", 10_000));
        assert_eq!(recovery.down_keys(), [] as [&str; 0]);
    }

    #[test]
    fn failed_probe_resets_successes_and_restarts_interval() {
        let mut recovery = tracker();
        recovery.mark_down("db", 0);
        assert_eq!(
            recovery.record_probe(&"db", true, 10),
            RecoveryState::Probing { successes: 1 }
        );
        assert_eq!(recovery.record_probe(&"db", false, 20), RecoveryState::Down);
        assert!(!recovery.probe_due(&"db", 29));
        assert!(recovery.probe_due(&"db", 30));
        assert_eq!(
            recovery.record_probe(&"db", true, 30),
            RecoveryState::Probing { successes: 1 }
        );
    }

    #[test]
    fn mark_down_after_recovery_resets_state() {
        let mut recovery = tracker();
        recovery.mark_down("db", 0);
        recovery.record_probe(&"db", true, 10);
        recovery.record_probe(&"db", true, 20);
        assert_eq!(recovery.record_probe(&"db", true, 30), RecoveryState::Up);
        recovery.mark_down("db", 40);
        assert_eq!(recovery.state(&"db"), RecoveryState::Down);
        assert!(!recovery.probe_due(&"db", 49));
        assert!(recovery.probe_due(&"db", 50));
        assert_eq!(recovery.down_keys(), vec!["db"]);
    }

    #[test]
    fn probe_recorded_for_up_key_changes_nothing() {
        let mut recovery = RecoveryTracker::new(1, 10).expect("positive configuration");
        recovery.mark_down("db", 0);
        assert_eq!(recovery.record_probe(&"db", true, 10), RecoveryState::Up);
        assert_eq!(recovery.record_probe(&"db", false, 20), RecoveryState::Up);
        assert_eq!(recovery.state(&"db"), RecoveryState::Up);
    }

    #[test]
    fn down_keys_lists_only_unrecovered_keys() {
        let mut recovery = RecoveryTracker::new(1, 10).expect("positive configuration");
        recovery.mark_down("a", 0);
        recovery.mark_down("b", 0);
        recovery.mark_down("c", 0);
        assert_eq!(recovery.record_probe(&"b", true, 10), RecoveryState::Up);
        let mut down = recovery.down_keys();
        down.sort_unstable();
        assert_eq!(down, vec!["a", "c"]);
    }
}

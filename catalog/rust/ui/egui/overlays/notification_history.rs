//! Bounded notification history filter and acknowledgement state model.

use std::collections::VecDeque;

/// Severity tier for a recorded workspace notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistorySeverity {
    /// Informational message.
    Info,
    /// Non-blocking warning requiring attention.
    Warning,
    /// Operation failure requiring recovery.
    Error,
}

/// One retained notification record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    /// Stable unique notification identifier.
    pub id: u64,
    /// Severity tier.
    pub severity: HistorySeverity,
    /// Short headline.
    pub title: String,
    /// Optional detail body.
    pub detail: String,
    /// Caller-formatted timestamp label.
    pub timestamp: String,
    /// Whether the user has read or acknowledged this item.
    pub read: bool,
}

/// Filter controlling which entries are visible in history views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HistoryFilter {
    /// Show every retained notification.
    #[default]
    All,
    /// Show only unread entries.
    Unread,
    /// Show only warnings and errors.
    Alerts,
}

/// Fixed-capacity newest-first notification history log with deduplicated IDs.
#[derive(Clone, Debug)]
pub struct NotificationHistory {
    max_entries: usize,
    entries: VecDeque<HistoryEntry>,
}

impl NotificationHistory {
    /// Creates a bounded history log retaining up to `max_entries` newest items.
    /// Zero capacity retains no items.
    #[must_use]
    pub const fn new(max_entries: usize) -> Self {
        Self {
            max_entries,
            entries: VecDeque::new(),
        }
    }

    /// Number of retained notifications.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no notifications are retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Prepends `entry`, replacing any existing entry with the same `id`, and
    /// evicts the oldest entry when capacity is exceeded.
    pub fn push(&mut self, entry: HistoryEntry) {
        if self.max_entries == 0 {
            return;
        }
        self.entries.retain(|existing| existing.id != entry.id);
        self.entries.push_front(entry);
        while self.entries.len() > self.max_entries {
            let _ = self.entries.pop_back();
        }
    }

    /// Marks one notification read by ID. Returns `true` if state changed.
    pub fn mark_read(&mut self, id: u64) -> bool {
        if let Some(item) = self.entries.iter_mut().find(|e| e.id == id)
            && !item.read
        {
            item.read = true;
            return true;
        }
        false
    }

    /// Marks all retained notifications read. Returns the number newly marked.
    pub fn mark_all_read(&mut self) -> usize {
        let mut changed = 0_usize;
        for item in &mut self.entries {
            if !item.read {
                item.read = true;
                changed = changed.saturating_add(1);
            }
        }
        changed
    }

    /// Removes one notification by ID.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() != before
    }

    /// Number of unread retained entries.
    #[must_use]
    pub fn unread_count(&self) -> usize {
        self.entries.iter().filter(|e| !e.read).count()
    }

    /// Returns entries matching `filter` in newest-first order.
    #[must_use]
    pub fn visible(&self, filter: HistoryFilter) -> Vec<&HistoryEntry> {
        self.entries
            .iter()
            .filter(|entry| match filter {
                HistoryFilter::All => true,
                HistoryFilter::Unread => !entry.read,
                HistoryFilter::Alerts => matches!(
                    entry.severity,
                    HistorySeverity::Warning | HistorySeverity::Error
                ),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: u64, severity: HistorySeverity, read: bool) -> HistoryEntry {
        HistoryEntry {
            id,
            severity,
            title: format!("Event {id}"),
            detail: String::new(),
            timestamp: String::from("12:00"),
            read,
        }
    }

    #[test]
    fn deduplicates_evicts_oldest_and_filters_unread_warnings_and_errors() {
        let mut log = NotificationHistory::new(3);
        log.push(entry(1, HistorySeverity::Info, false));
        log.push(entry(2, HistorySeverity::Warning, false));
        log.push(entry(3, HistorySeverity::Error, true));
        // Duplicate ID 1 replaces prior entry and moves to front.
        log.push(entry(1, HistorySeverity::Info, false));
        assert_eq!(
            log.visible(HistoryFilter::All)
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            vec![1, 3, 2]
        );
        assert_eq!(log.unread_count(), 2);
        assert_eq!(
            log.visible(HistoryFilter::Alerts)
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            vec![3, 2]
        );
        assert!(log.mark_read(1));
        assert!(!log.mark_read(1));
        assert!(!log.mark_read(999));
        assert_eq!(log.visible(HistoryFilter::Unread).len(), 1);
        assert_eq!(log.mark_all_read(), 1);
        assert_eq!(log.mark_all_read(), 0);
        assert_eq!(log.unread_count(), 0);
        assert!(log.dismiss(2));
        assert!(!log.dismiss(99));
        assert_eq!(log.len(), 2);
        assert!(!log.is_empty());
    }

    #[test]
    fn zero_capacity_retains_no_notifications() {
        let mut log = NotificationHistory::new(0);
        log.push(entry(1, HistorySeverity::Error, false));
        assert_eq!(log.visible(HistoryFilter::All), [] as [&HistoryEntry; 0]);
        assert!(log.is_empty());
        assert_eq!(log.unread_count(), 0);
    }
}

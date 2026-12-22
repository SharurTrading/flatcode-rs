//! Groups activity ticks into sessions separated by an idle gap.

use std::fmt;

/// Why a session window configuration was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionWindowConfigError {
    /// The idle gap was zero, so no activity could extend a session.
    ZeroGap,
}

impl fmt::Display for SessionWindowConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("session gap must be positive")
    }
}

impl std::error::Error for SessionWindowConfigError {}

/// A session that ended because activity stopped for longer than the gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClosedSession {
    /// Session identifier, starting at 1.
    pub id: u64,
    /// Tick of the session's first event.
    pub started_at: u64,
    /// Tick of the session's most recent event.
    pub last_activity_at: u64,
    /// Number of events recorded in the session.
    pub event_count: u64,
}

/// What recording one event did to session membership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    /// A new session began with this event.
    Started {
        /// Identifier of the new session.
        session: u64,
        /// The session this event implicitly closed, if one was open.
        previous: Option<ClosedSession>,
    },
    /// The open session absorbed this event.
    Extended {
        /// Identifier of the open session.
        session: u64,
    },
}

#[derive(Debug, Clone, Copy)]
struct OpenSession {
    id: u64,
    started_at: u64,
    last_activity_at: u64,
    event_count: u64,
}

impl OpenSession {
    fn close(self) -> ClosedSession {
        ClosedSession {
            id: self.id,
            started_at: self.started_at,
            last_activity_at: self.last_activity_at,
            event_count: self.event_count,
        }
    }
}

/// Tracks sessions delimited by inactivity gaps over caller ticks.
///
/// An event starts a new session when none is open or when the tick
/// distance since the last activity is strictly greater than the gap;
/// starting a session implicitly closes the previous one and reports
/// it. A backward tick (earlier than the last activity) counts as a
/// zero gap, extends the open session, and does not move its last
/// activity tick backward. Session ids start at 1 and saturate at
/// `u64::MAX`, so only a run with that many sessions could reuse an id.
#[derive(Debug)]
pub struct SessionWindow {
    gap_ticks: u64,
    open: Option<OpenSession>,
    next_id: u64,
}

impl SessionWindow {
    /// Creates a session window with a positive idle gap in ticks.
    ///
    /// # Errors
    /// Returns [`SessionWindowConfigError::ZeroGap`] when `gap_ticks`
    /// is zero.
    pub fn new(gap_ticks: u64) -> Result<Self, SessionWindowConfigError> {
        if gap_ticks == 0 {
            return Err(SessionWindowConfigError::ZeroGap);
        }
        Ok(Self {
            gap_ticks,
            open: None,
            next_id: 1,
        })
    }

    /// Records activity at `now_tick` and reports the session outcome.
    pub fn record(&mut self, now_tick: u64) -> SessionEvent {
        match self.open {
            Some(open) if now_tick.saturating_sub(open.last_activity_at) <= self.gap_ticks => {
                if let Some(current) = self.open.as_mut() {
                    current.event_count = current.event_count.saturating_add(1);
                    current.last_activity_at = current.last_activity_at.max(now_tick);
                    return SessionEvent::Extended {
                        session: current.id,
                    };
                }
                self.start(now_tick, None)
            }
            Some(_) => {
                let previous = self.open.take().map(OpenSession::close);
                self.start(now_tick, previous)
            }
            None => self.start(now_tick, None),
        }
    }

    /// Closes the open session when it has been idle past the gap.
    ///
    /// Returns the closed session, or `None` when no session is open or
    /// the idle distance does not exceed the gap yet.
    pub fn close_if_idle(&mut self, now_tick: u64) -> Option<ClosedSession> {
        let open = self.open?;
        if now_tick.saturating_sub(open.last_activity_at) > self.gap_ticks {
            self.open.take().map(OpenSession::close)
        } else {
            None
        }
    }

    /// Returns the open session's identifier, if one is open.
    #[must_use]
    pub fn current_session(&self) -> Option<u64> {
        self.open.map(|open| open.id)
    }

    /// Returns the open session's event count, or zero when none is open.
    #[must_use]
    pub fn event_count(&self) -> u64 {
        self.open.map_or(0, |open| open.event_count)
    }

    /// Returns the configured idle gap in ticks.
    #[must_use]
    pub fn gap_ticks(&self) -> u64 {
        self.gap_ticks
    }

    fn start(&mut self, now_tick: u64, previous: Option<ClosedSession>) -> SessionEvent {
        let session = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.open = Some(OpenSession {
            id: session,
            started_at: now_tick,
            last_activity_at: now_tick,
            event_count: 1,
        });
        SessionEvent::Started { session, previous }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_gap_is_rejected() {
        assert_eq!(
            SessionWindow::new(0).expect_err("zero gap"),
            SessionWindowConfigError::ZeroGap
        );
        let window = SessionWindow::new(10).expect("valid gap");
        assert_eq!(window.gap_ticks(), 10);
        assert_eq!(window.current_session(), None);
        assert_eq!(window.event_count(), 0);
    }

    #[test]
    fn first_event_starts_session_one() {
        let mut window = window();
        assert_eq!(
            window.record(100),
            SessionEvent::Started {
                session: 1,
                previous: None,
            }
        );
        assert_eq!(window.current_session(), Some(1));
        assert_eq!(window.event_count(), 1);
    }

    #[test]
    fn events_within_the_gap_extend_the_session() {
        let mut window = window();
        window.record(100);
        // A distance equal to the gap still extends.
        assert_eq!(window.record(110), SessionEvent::Extended { session: 1 });
        assert_eq!(window.record(111), SessionEvent::Extended { session: 1 });
        assert_eq!(window.event_count(), 3);
    }

    #[test]
    fn an_event_past_the_gap_starts_a_new_session_and_reports_the_old() {
        let mut window = window();
        window.record(100);
        window.record(105);
        assert_eq!(
            window.record(116),
            SessionEvent::Started {
                session: 2,
                previous: Some(ClosedSession {
                    id: 1,
                    started_at: 100,
                    last_activity_at: 105,
                    event_count: 2,
                }),
            }
        );
        assert_eq!(window.current_session(), Some(2));
        assert_eq!(window.event_count(), 1);
    }

    #[test]
    fn close_if_idle_needs_the_gap_to_be_exceeded() {
        let mut window = window();
        window.record(100);
        assert_eq!(window.close_if_idle(110), None);
        assert_eq!(
            window.close_if_idle(111),
            Some(ClosedSession {
                id: 1,
                started_at: 100,
                last_activity_at: 100,
                event_count: 1,
            })
        );
        assert_eq!(window.current_session(), None);
        assert_eq!(window.close_if_idle(500), None);
    }

    #[test]
    fn backward_ticks_extend_without_moving_last_activity_back() {
        let mut window = window();
        window.record(100);
        assert_eq!(window.record(90), SessionEvent::Extended { session: 1 });
        // Last activity stays at 100, so 111 exceeds the gap of 10.
        assert_eq!(window.close_if_idle(110), None);
        let closed = window.close_if_idle(111).expect("idle past the gap");
        assert_eq!(closed.last_activity_at, 100);
        assert_eq!(closed.event_count, 2);
    }

    #[test]
    fn sessions_after_an_explicit_close_get_fresh_ids() {
        let mut window = window();
        window.record(0);
        window.close_if_idle(100).expect("closes");
        assert_eq!(
            window.record(200),
            SessionEvent::Started {
                session: 2,
                previous: None,
            }
        );
    }

    fn window() -> SessionWindow {
        SessionWindow::new(10).expect("valid gap")
    }
}

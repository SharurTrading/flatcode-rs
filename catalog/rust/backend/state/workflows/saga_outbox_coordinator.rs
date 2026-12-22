//! Drive a saga's forward and compensating commands through an outbox.
//!
//! Exactly one command is in flight at a time. Each forward step must be
//! acknowledged before the next is enqueued; when a forward step exhausts
//! its delivery attempts, the already-completed steps are compensated in
//! reverse order.

use std::collections::VecDeque;
use std::fmt;

use crate::outbox_relay::{NackOutcome, OutboxRelay, ZeroMaxAttempts};

/// One command travelling through the outbox, tagged with its direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SagaCommand<C> {
    /// A forward step of the saga.
    Forward(C),
    /// Compensation for a completed forward step.
    Compensate(C),
}

/// Why a saga plan was rejected; the coordinator is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    /// A saga needs at least one step.
    Empty,
    /// This coordinator already holds a plan, running or finished.
    AlreadyPlanned,
}

impl fmt::Display for PlanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("saga plan must contain at least one step"),
            Self::AlreadyPlanned => formatter.write_str("saga coordinator already holds a plan"),
        }
    }
}

impl std::error::Error for PlanError {}

/// Where the saga currently stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SagaStatus {
    /// No plan has been accepted yet.
    Unplanned,
    /// A plan is stored but nothing has been enqueued.
    Planned,
    /// Forward steps are being dispatched.
    Running,
    /// A forward step died; compensations are being dispatched.
    Compensating,
    /// Every forward step was acknowledged.
    Completed,
    /// The saga failed: compensation finished, was impossible, or died.
    Failed,
}

/// What an acknowledgement or failure report did to the saga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinatorEvent {
    /// A forward step was acknowledged and the next one was enqueued.
    Advanced,
    /// The last forward step was acknowledged; the saga is complete.
    SagaCompleted,
    /// A forward step died and the first compensation was enqueued.
    CompensationStarted,
    /// A compensation was acknowledged and the next one was enqueued.
    CompensationAdvanced,
    /// The saga is failed: compensation ran out, or a compensation died
    /// and the remaining compensations were abandoned.
    SagaFailed,
    /// The in-flight command stays pending for another delivery attempt.
    RetryPending,
    /// The key is not the in-flight command; nothing changed.
    Unknown,
}

/// Sequenced saga dispatch with outbox leasing, retries and dead letters.
///
/// Keys are step indexes: the first planned step is key 0, and a
/// compensation travels under the index of the step it undoes. Acknowledge
/// or negatively acknowledge only keys handed out by
/// [`next_dispatch`](Self::next_dispatch); any other key is
/// [`CoordinatorEvent::Unknown`] and changes nothing.
///
/// When a forward step dies, the steps that were never dispatched and
/// the dead step's own compensation are dropped without dispatch. When a
/// compensation dies, the saga fails at once and every remaining
/// compensation is abandoned (dropped, never dispatched): that loud
/// failure is the caller's signal for manual recovery. Dead commands
/// stay available through [`take_dead`](Self::take_dead).
#[derive(Debug)]
pub struct SagaOutboxCoordinator<C> {
    relay: OutboxRelay<u64, SagaCommand<C>>,
    status: SagaStatus,
    upcoming: VecDeque<(u64, C, C)>,
    in_flight: Option<u64>,
    in_flight_compensation: Option<C>,
    completed_compensations: Vec<(u64, C)>,
}

impl<C> SagaOutboxCoordinator<C> {
    /// Creates an unplanned coordinator with a per-command attempt limit.
    ///
    /// # Errors
    /// Returns [`ZeroMaxAttempts`] if `max_attempts` is zero.
    pub fn new(max_attempts: usize) -> Result<Self, ZeroMaxAttempts> {
        Ok(Self {
            relay: OutboxRelay::new(max_attempts)?,
            status: SagaStatus::Unplanned,
            upcoming: VecDeque::new(),
            in_flight: None,
            in_flight_compensation: None,
            completed_compensations: Vec::new(),
        })
    }

    /// Stores the saga's steps as `(forward, compensation)` pairs.
    ///
    /// One coordinator runs one saga: planning is rejected once a plan
    /// exists, even after that saga completed or failed.
    ///
    /// # Errors
    /// Returns [`PlanError::AlreadyPlanned`] when a plan is already held,
    /// or [`PlanError::Empty`] for a plan with no steps.
    pub fn plan(&mut self, steps: Vec<(C, C)>) -> Result<(), PlanError> {
        if self.status != SagaStatus::Unplanned {
            return Err(PlanError::AlreadyPlanned);
        }
        if steps.is_empty() {
            return Err(PlanError::Empty);
        }
        self.upcoming = steps
            .into_iter()
            .enumerate()
            .map(|(index, (forward, compensation))| {
                (
                    u64::try_from(index).unwrap_or(u64::MAX),
                    forward,
                    compensation,
                )
            })
            .collect();
        self.status = SagaStatus::Planned;
        Ok(())
    }

    /// Enqueues the first forward step and returns its outbox key.
    ///
    /// Returns `None` unless the coordinator holds a fresh plan, so a
    /// second `start` never enqueues a step twice. Lease the command
    /// itself with [`next_dispatch`](Self::next_dispatch).
    pub fn start(&mut self) -> Option<u64> {
        if self.status != SagaStatus::Planned {
            return None;
        }
        let (key, forward, compensation) = self.upcoming.pop_front()?;
        self.enqueue(key, SagaCommand::Forward(forward));
        self.in_flight = Some(key);
        self.in_flight_compensation = Some(compensation);
        self.status = SagaStatus::Running;
        Some(key)
    }

    /// Leases the single in-flight command for one delivery attempt.
    ///
    /// Leases follow [`OutboxRelay::lease_batch`] with a batch of one at
    /// caller-supplied ticks; each lease counts as an attempt against
    /// the limit given at construction. Returns an empty list when no
    /// command is dispatchable, including while a lease is unexpired.
    pub fn next_dispatch(
        &mut self,
        now_tick: u64,
        lease_ticks: u64,
    ) -> Vec<(u64, &SagaCommand<C>)> {
        self.relay.lease_batch(1, now_tick, lease_ticks)
    }

    /// Reports that the in-flight command under `key` was delivered.
    ///
    /// A forward acknowledgement records that step's compensation for a
    /// possible rollback, then enqueues the next forward step or
    /// completes the saga. A compensation acknowledgement enqueues the
    /// next compensation in reverse step order, or fails the saga when
    /// none remain (the rollback is done, so the saga has failed).
    pub fn on_ack(&mut self, key: u64) -> CoordinatorEvent {
        if self.in_flight != Some(key) || self.relay.attempts(&key).is_none() {
            return CoordinatorEvent::Unknown;
        }
        let Some(command) = self.relay.ack(&key) else {
            return CoordinatorEvent::Unknown;
        };
        self.in_flight = None;
        match command {
            SagaCommand::Forward(_delivered) => {
                if let Some(compensation) = self.in_flight_compensation.take() {
                    self.completed_compensations.push((key, compensation));
                }
                if let Some((next_key, forward, compensation)) = self.upcoming.pop_front() {
                    self.enqueue(next_key, SagaCommand::Forward(forward));
                    self.in_flight = Some(next_key);
                    self.in_flight_compensation = Some(compensation);
                    CoordinatorEvent::Advanced
                } else {
                    self.status = SagaStatus::Completed;
                    CoordinatorEvent::SagaCompleted
                }
            }
            SagaCommand::Compensate(_delivered) => {
                if self.enqueue_next_compensation() {
                    CoordinatorEvent::CompensationAdvanced
                } else {
                    self.status = SagaStatus::Failed;
                    CoordinatorEvent::SagaFailed
                }
            }
        }
    }

    /// Reports that delivering the in-flight command under `key` failed.
    ///
    /// Below the attempt limit the command simply becomes leasable again
    /// ([`CoordinatorEvent::RetryPending`], saga unchanged). At the limit
    /// a dead forward step starts compensation of the completed steps, or
    /// fails the saga when nothing completed; a dead compensation fails
    /// the saga immediately and abandons the remaining compensations.
    pub fn on_nack(&mut self, key: u64) -> CoordinatorEvent {
        if self.in_flight != Some(key) {
            return CoordinatorEvent::Unknown;
        }
        match self.relay.nack(&key) {
            NackOutcome::Unknown => CoordinatorEvent::Unknown,
            NackOutcome::RetryPending => CoordinatorEvent::RetryPending,
            NackOutcome::MovedToDead => {
                self.in_flight = None;
                // The dead step never completed, so its compensation
                // must not run; undispatched steps are dropped too.
                self.in_flight_compensation = None;
                self.upcoming.clear();
                if self.status == SagaStatus::Compensating {
                    self.completed_compensations.clear();
                    self.status = SagaStatus::Failed;
                    CoordinatorEvent::SagaFailed
                } else if self.enqueue_next_compensation() {
                    self.status = SagaStatus::Compensating;
                    CoordinatorEvent::CompensationStarted
                } else {
                    self.status = SagaStatus::Failed;
                    CoordinatorEvent::SagaFailed
                }
            }
        }
    }

    /// Returns where the saga currently stands.
    #[must_use]
    pub fn status(&self) -> SagaStatus {
        self.status
    }

    /// Returns how many commands sit on the outbox dead list.
    #[must_use]
    pub fn dead_count(&self) -> usize {
        self.relay.dead_count()
    }

    /// Drains the dead list in the order commands died.
    pub fn take_dead(&mut self) -> Vec<(u64, SagaCommand<C>)> {
        self.relay.take_dead()
    }

    /// Enqueues the latest completed step's compensation, if one remains.
    fn enqueue_next_compensation(&mut self) -> bool {
        let Some((key, compensation)) = self.completed_compensations.pop() else {
            return false;
        };
        self.enqueue(key, SagaCommand::Compensate(compensation));
        self.in_flight = Some(key);
        true
    }

    /// Enqueues one command under a key unique among pending entries.
    ///
    /// Keys are step indexes and only one command is ever pending, so the
    /// duplicate rejection cannot trigger; a rejected command would be
    /// dropped rather than dispatched twice.
    fn enqueue(&mut self, key: u64, command: SagaCommand<C>) {
        if let Err((_key, _command)) = self.relay.enqueue(key, command) {
            debug_assert!(false, "saga keys are unique among pending commands");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coordinator(max_attempts: usize) -> SagaOutboxCoordinator<&'static str> {
        let mut coordinator =
            SagaOutboxCoordinator::new(max_attempts).expect("positive attempt limit");
        coordinator
            .plan(vec![
                ("book-flight", "cancel-flight"),
                ("book-hotel", "cancel-hotel"),
                ("charge-card", "refund-card"),
            ])
            .expect("three step plan");
        coordinator
    }

    fn dispatch_one<'a>(
        coordinator: &'a mut SagaOutboxCoordinator<&'static str>,
        now_tick: u64,
    ) -> Vec<(u64, &'a SagaCommand<&'static str>)> {
        coordinator.next_dispatch(now_tick, 10)
    }

    #[test]
    fn rejects_zero_attempts_and_bad_plans() {
        assert!(matches!(
            SagaOutboxCoordinator::<&str>::new(0),
            Err(ZeroMaxAttempts)
        ));
        let mut coordinator = SagaOutboxCoordinator::new(1).expect("positive limit");
        assert_eq!(coordinator.plan(Vec::new()), Err(PlanError::Empty));
        assert_eq!(coordinator.status(), SagaStatus::Unplanned);
        assert_eq!(coordinator.start(), None);
        coordinator
            .plan(vec![("only", "undo-only")])
            .expect("first plan");
        assert_eq!(
            coordinator.plan(vec![("again", "undo-again")]),
            Err(PlanError::AlreadyPlanned)
        );
        assert_eq!(coordinator.status(), SagaStatus::Planned);
    }

    #[test]
    fn happy_path_dispatches_each_forward_in_order_then_completes() {
        let mut coordinator = coordinator(2);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(coordinator.start(), None);
        assert_eq!(coordinator.status(), SagaStatus::Running);

        assert_eq!(
            dispatch_one(&mut coordinator, 0),
            vec![(0, &SagaCommand::Forward("book-flight"))]
        );
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(
            dispatch_one(&mut coordinator, 10),
            vec![(1, &SagaCommand::Forward("book-hotel"))]
        );
        assert_eq!(coordinator.on_ack(1), CoordinatorEvent::Advanced);
        assert_eq!(
            dispatch_one(&mut coordinator, 20),
            vec![(2, &SagaCommand::Forward("charge-card"))]
        );
        assert_eq!(coordinator.on_ack(2), CoordinatorEvent::SagaCompleted);
        assert_eq!(coordinator.status(), SagaStatus::Completed);
        assert_eq!(dispatch_one(&mut coordinator, 30).len(), 0);
        assert_eq!(coordinator.dead_count(), 0);
    }

    #[test]
    fn failure_at_second_of_three_steps_compensates_only_the_first() {
        let mut coordinator = coordinator(1);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(
            dispatch_one(&mut coordinator, 10),
            vec![(1, &SagaCommand::Forward("book-hotel"))]
        );
        assert_eq!(
            coordinator.on_nack(1),
            CoordinatorEvent::CompensationStarted
        );
        assert_eq!(coordinator.status(), SagaStatus::Compensating);
        assert_eq!(
            dispatch_one(&mut coordinator, 20),
            vec![(0, &SagaCommand::Compensate("cancel-flight"))]
        );
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::SagaFailed);
        assert_eq!(coordinator.status(), SagaStatus::Failed);
        assert_eq!(dispatch_one(&mut coordinator, 30).len(), 0);
        assert_eq!(
            coordinator.take_dead(),
            vec![(1, SagaCommand::Forward("book-hotel"))]
        );
    }

    #[test]
    fn failure_at_the_first_step_fails_without_any_compensation() {
        let mut coordinator = coordinator(1);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_nack(0), CoordinatorEvent::SagaFailed);
        assert_eq!(coordinator.status(), SagaStatus::Failed);
        assert_eq!(dispatch_one(&mut coordinator, 10).len(), 0);
        assert_eq!(coordinator.dead_count(), 1);
    }

    #[test]
    fn nack_below_the_limit_retries_the_same_step_unchanged() {
        let mut coordinator = coordinator(2);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_nack(0), CoordinatorEvent::RetryPending);
        assert_eq!(coordinator.status(), SagaStatus::Running);
        assert_eq!(
            dispatch_one(&mut coordinator, 1),
            vec![(0, &SagaCommand::Forward("book-flight"))]
        );
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(
            dispatch_one(&mut coordinator, 10),
            vec![(1, &SagaCommand::Forward("book-hotel"))]
        );
    }

    #[test]
    fn compensations_run_in_reverse_step_order() {
        let mut coordinator = coordinator(1);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(dispatch_one(&mut coordinator, 10).len(), 1);
        assert_eq!(coordinator.on_ack(1), CoordinatorEvent::Advanced);
        assert_eq!(dispatch_one(&mut coordinator, 20).len(), 1);
        assert_eq!(
            coordinator.on_nack(2),
            CoordinatorEvent::CompensationStarted
        );
        assert_eq!(
            dispatch_one(&mut coordinator, 30),
            vec![(1, &SagaCommand::Compensate("cancel-hotel"))]
        );
        assert_eq!(
            coordinator.on_ack(1),
            CoordinatorEvent::CompensationAdvanced
        );
        assert_eq!(
            dispatch_one(&mut coordinator, 40),
            vec![(0, &SagaCommand::Compensate("cancel-flight"))]
        );
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::SagaFailed);
        assert_eq!(coordinator.status(), SagaStatus::Failed);
    }

    #[test]
    fn dead_compensation_fails_at_once_and_abandons_the_rest() {
        let mut coordinator = coordinator(1);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(dispatch_one(&mut coordinator, 10).len(), 1);
        assert_eq!(coordinator.on_ack(1), CoordinatorEvent::Advanced);
        assert_eq!(dispatch_one(&mut coordinator, 20).len(), 1);
        assert_eq!(
            coordinator.on_nack(2),
            CoordinatorEvent::CompensationStarted
        );
        assert_eq!(
            dispatch_one(&mut coordinator, 30),
            vec![(1, &SagaCommand::Compensate("cancel-hotel"))]
        );
        assert_eq!(coordinator.on_nack(1), CoordinatorEvent::SagaFailed);
        assert_eq!(coordinator.status(), SagaStatus::Failed);
        // The flight compensation is never dispatched after this point.
        assert_eq!(dispatch_one(&mut coordinator, 40).len(), 0);
        assert_eq!(coordinator.dead_count(), 2);
    }

    #[test]
    fn unknown_keys_change_nothing() {
        let mut coordinator = coordinator(1);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Unknown);
        assert_eq!(coordinator.on_nack(0), CoordinatorEvent::Unknown);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(coordinator.on_ack(9), CoordinatorEvent::Unknown);
        assert_eq!(coordinator.on_nack(9), CoordinatorEvent::Unknown);
        assert_eq!(coordinator.status(), SagaStatus::Running);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Advanced);
        assert_eq!(coordinator.on_ack(0), CoordinatorEvent::Unknown);
    }

    #[test]
    fn unexpired_lease_is_not_dispatched_twice() {
        let mut coordinator = coordinator(2);
        assert_eq!(coordinator.start(), Some(0));
        assert_eq!(dispatch_one(&mut coordinator, 0).len(), 1);
        assert_eq!(dispatch_one(&mut coordinator, 5).len(), 0);
        assert_eq!(dispatch_one(&mut coordinator, 10).len(), 1);
        assert_eq!(coordinator.on_nack(0), CoordinatorEvent::SagaFailed);
        assert_eq!(coordinator.status(), SagaStatus::Failed);
    }
}

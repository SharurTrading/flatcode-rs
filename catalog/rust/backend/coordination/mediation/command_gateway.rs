//! Validate, route and idempotently dispatch one command.
//!
//! One `handle` call runs every validator, picks a handler through a
//! decision table, and only then claims the idempotency key, so a
//! rejected or unroutable command can be corrected and resent under the
//! same key.
//!
//! ```
//! use app_components::command_gateway::{CommandGateway, CommandHandler, DecisionRow, GatewayOutcome};
//!
//! fn positive(amount: &i32) -> Result<(), &'static str> {
//!     if *amount > 0 { Ok(()) } else { Err("amount must be positive") }
//! }
//! fn is_large(amount: &i32) -> bool { *amount >= 100 }
//! fn handle_large(amount: &i32) -> Result<String, &'static str> {
//!     Ok(format!("large:{amount}"))
//! }
//! fn handle_small(amount: &i32) -> Result<String, &'static str> {
//!     Ok(format!("small:{amount}"))
//! }
//!
//! let mut gateway = CommandGateway::new(vec![positive], 8, 32)?;
//! let routes = [
//!     DecisionRow::new(&[is_large], 0),
//!     DecisionRow::new(&[], 1),
//! ];
//! let handlers: [CommandHandler<i32, String, &str>; 2] = [handle_large, handle_small];
//! assert_eq!(
//!     gateway.handle("order-1", &150, &routes, &handlers),
//!     GatewayOutcome::Handled(String::from("large:150"))
//! );
//! assert_eq!(
//!     gateway.handle("order-1", &150, &routes, &handlers),
//!     GatewayOutcome::Duplicate
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub use crate::decision_table::DecisionRow;
use crate::decision_table::evaluate_first;
use crate::idempotency::IdempotencyError;
use crate::idempotent_dispatch::{DispatchError, DispatchOutcome, IdempotentDispatch};
use crate::validation_pipeline::{Validator, collect_validation_errors};

/// One routed command handler: turns a validated command into a result.
pub type CommandHandler<T, R, E> = fn(&T) -> Result<R, E>;

/// Outcome of one gateway command, in the order outcomes can occur.
#[derive(Debug, PartialEq, Eq)]
pub enum GatewayOutcome<R, VE, E> {
    /// Validation failed with every validator's error, in validator
    /// order. The idempotency key was not claimed.
    Invalid(Vec<VE>),
    /// No route matched, or the matched route named a handler index that
    /// does not exist. The idempotency key was not claimed.
    Unrouted,
    /// The key was already claimed by an earlier handled command; the
    /// handler did not run again.
    Duplicate,
    /// The handler ran under this key and produced its result.
    Handled(R),
    /// The idempotency key could not be claimed (invalid key or full
    /// claim table); the handler did not run.
    ClaimFailed(IdempotencyError),
    /// The handler failed; its key claim was forgotten, so the same key
    /// may be retried.
    HandlerFailed(E),
}

/// A validate-then-route-then-dispatch pipeline for commands of type `T`.
///
/// Validators and routes run before the idempotency claim on purpose:
/// validation and routing failures never burn the caller's key, so the
/// caller can fix the command (or the routes) and resend it with the
/// same key. A handler that succeeds keeps its claim, which makes later
/// duplicates cheap no-ops; a handler that fails forgets its claim, so
/// the command may be retried.
pub struct CommandGateway<T, VE> {
    validators: Vec<Validator<T, VE>>,
    dispatch: IdempotentDispatch,
}

impl<T, VE> CommandGateway<T, VE> {
    /// Creates a gateway with fixed validators and claim bounds.
    ///
    /// `idempotency_capacity` bounds how many keys stay claimed at once
    /// and `max_key_bytes` bounds one key's length; see
    /// [`IdempotentDispatch::new`].
    ///
    /// # Errors
    /// Returns an error if either configured bound is zero.
    pub fn new(
        validators: Vec<Validator<T, VE>>,
        idempotency_capacity: usize,
        max_key_bytes: usize,
    ) -> Result<Self, IdempotencyError> {
        Ok(Self {
            validators,
            dispatch: IdempotentDispatch::new(idempotency_capacity, max_key_bytes)?,
        })
    }

    /// Returns how many idempotency keys are currently claimed.
    #[must_use]
    pub fn claimed_count(&self) -> usize {
        self.dispatch.claimed_count()
    }
}

impl<T: 'static, VE> CommandGateway<T, VE> {
    /// Validates, routes and dispatches `input` under `key`.
    ///
    /// `routes` maps commands to handler indexes by first match (see
    /// [`evaluate_first`]); `handlers` is indexed by the matched route's
    /// outcome. The steps run strictly in the order of
    /// [`GatewayOutcome`]'s variants, and the key is claimed only in the
    /// final dispatch step.
    pub fn handle<R, E>(
        &mut self,
        key: &str,
        input: &T,
        routes: &[DecisionRow<T, usize>],
        handlers: &[CommandHandler<T, R, E>],
    ) -> GatewayOutcome<R, VE, E> {
        let errors = collect_validation_errors(input, &self.validators);
        if !errors.is_empty() {
            return GatewayOutcome::Invalid(errors);
        }
        let Some(&handler_index) = evaluate_first(input, routes) else {
            return GatewayOutcome::Unrouted;
        };
        let Some(&handler) = handlers.get(handler_index) else {
            return GatewayOutcome::Unrouted;
        };
        match self.dispatch.dispatch(key, || handler(input)) {
            Ok(DispatchOutcome::Executed(result)) => GatewayOutcome::Handled(result),
            Ok(DispatchOutcome::Duplicate) => GatewayOutcome::Duplicate,
            Err(DispatchError::Claim(error)) => GatewayOutcome::ClaimFailed(error),
            Err(DispatchError::Handler(error)) => GatewayOutcome::HandlerFailed(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handled_command_routes_by_first_match_and_claims_its_key() {
        let mut gateway = gateway();
        let order = Order {
            amount: 50,
            region: "eu",
        };
        assert_eq!(
            gateway.handle("o1", &order, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("eu-50"))
        );
        assert_eq!(gateway.claimed_count(), 1);
        let other = Order {
            amount: 50,
            region: "us",
        };
        assert_eq!(
            gateway.handle("o2", &other, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("other-50"))
        );
    }

    #[test]
    fn duplicate_key_does_not_run_the_handler_again() {
        let mut gateway = gateway();
        let order = Order {
            amount: 20,
            region: "us",
        };
        assert_eq!(
            gateway.handle("o1", &order, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("other-20"))
        );
        // Amount 13 would fail in the handler; Duplicate proves it never ran.
        let unlucky = Order {
            amount: 13,
            region: "us",
        };
        assert_eq!(
            gateway.handle("o1", &unlucky, &routes(), HANDLERS),
            GatewayOutcome::Duplicate
        );
        assert_eq!(gateway.claimed_count(), 1);
    }

    #[test]
    fn invalid_command_collects_every_error_and_keeps_the_key() {
        let mut gateway = gateway();
        let invalid = Order {
            amount: -1,
            region: "xx",
        };
        assert_eq!(
            gateway.handle("o1", &invalid, &routes(), HANDLERS),
            GatewayOutcome::Invalid(vec!["amount must be positive", "unknown region"])
        );
        assert_eq!(gateway.claimed_count(), 0);
        let corrected = Order {
            amount: 10,
            region: "eu",
        };
        assert_eq!(
            gateway.handle("o1", &corrected, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("eu-10"))
        );
    }

    #[test]
    fn unrouted_command_keeps_the_key_for_a_later_route() {
        let mut gateway = gateway();
        let order = Order {
            amount: 10,
            region: "us",
        };
        let european_only = [DecisionRow::new(&[is_european], 0)];
        assert_eq!(
            gateway.handle("o1", &order, &european_only, HANDLERS),
            GatewayOutcome::Unrouted
        );
        assert_eq!(gateway.claimed_count(), 0);
        assert_eq!(
            gateway.handle("o1", &order, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("other-10"))
        );
    }

    #[test]
    fn route_past_the_handler_list_is_unrouted_and_keeps_the_key() {
        let mut gateway = gateway();
        let order = Order {
            amount: 10,
            region: "eu",
        };
        let broken = [DecisionRow::new(&[], 7)];
        assert_eq!(
            gateway.handle("o1", &order, &broken, HANDLERS),
            GatewayOutcome::Unrouted
        );
        assert_eq!(gateway.claimed_count(), 0);
        assert_eq!(
            gateway.handle("o1", &order, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("eu-10"))
        );
    }

    #[test]
    fn handler_failure_forgets_the_key_so_a_retry_can_succeed() {
        let mut gateway = gateway();
        let unlucky = Order {
            amount: 13,
            region: "us",
        };
        assert_eq!(
            gateway.handle("o1", &unlucky, &routes(), HANDLERS),
            GatewayOutcome::HandlerFailed("unlucky amount")
        );
        assert_eq!(gateway.claimed_count(), 0);
        let fixed = Order {
            amount: 14,
            region: "us",
        };
        assert_eq!(
            gateway.handle("o1", &fixed, &routes(), HANDLERS),
            GatewayOutcome::Handled(String::from("other-14"))
        );
    }

    #[test]
    fn overlong_key_fails_the_claim_without_running_a_handler() {
        let mut gateway = CommandGateway::new(vec![positive_amount, known_region], 4, 4)
            .expect("valid configuration");
        let order = Order {
            amount: 10,
            region: "eu",
        };
        assert_eq!(
            gateway.handle("key-too-long", &order, &routes(), HANDLERS),
            GatewayOutcome::ClaimFailed(IdempotencyError::KeyTooLong)
        );
        assert_eq!(gateway.claimed_count(), 0);
    }

    #[test]
    fn invalid_configuration_is_rejected() {
        assert!(matches!(
            CommandGateway::<Order, &'static str>::new(Vec::new(), 0, 8),
            Err(IdempotencyError::ZeroCapacity)
        ));
        assert!(matches!(
            CommandGateway::<Order, &'static str>::new(Vec::new(), 8, 0),
            Err(IdempotencyError::ZeroKeyLengthLimit)
        ));
    }

    #[test]
    fn no_validators_and_a_catch_all_route_handle_anything() {
        let mut gateway: CommandGateway<Order, &'static str> =
            CommandGateway::new(Vec::new(), 2, 8).expect("valid configuration");
        let order = Order {
            amount: -5,
            region: "xx",
        };
        let catch_all = [DecisionRow::new(&[], 1)];
        assert_eq!(
            gateway.handle("o1", &order, &catch_all, HANDLERS),
            GatewayOutcome::Handled(String::from("other--5"))
        );
    }

    #[derive(Debug, Clone, Copy)]
    struct Order {
        amount: i32,
        region: &'static str,
    }

    fn positive_amount(order: &Order) -> Result<(), &'static str> {
        if order.amount > 0 {
            Ok(())
        } else {
            Err("amount must be positive")
        }
    }

    fn known_region(order: &Order) -> Result<(), &'static str> {
        if order.region == "eu" || order.region == "us" {
            Ok(())
        } else {
            Err("unknown region")
        }
    }

    fn is_european(order: &Order) -> bool {
        order.region == "eu"
    }

    fn handle_european(order: &Order) -> Result<String, &'static str> {
        if order.amount > 1_000 {
            Err("european limit exceeded")
        } else {
            Ok(format!("eu-{}", order.amount))
        }
    }

    fn handle_other(order: &Order) -> Result<String, &'static str> {
        if order.amount == 13 {
            Err("unlucky amount")
        } else {
            Ok(format!("other-{}", order.amount))
        }
    }

    fn gateway() -> CommandGateway<Order, &'static str> {
        CommandGateway::new(vec![positive_amount, known_region], 4, 16)
            .expect("valid configuration")
    }

    fn routes() -> Vec<DecisionRow<Order, usize>> {
        vec![
            DecisionRow::new(&[is_european], 0),
            DecisionRow::new(&[], 1),
        ]
    }

    const HANDLERS: &[CommandHandler<Order, String, &'static str>] =
        &[handle_european, handle_other];
}

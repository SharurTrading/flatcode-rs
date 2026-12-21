//! Model a deterministic outbound port fake with an ordered script of expected inputs and owned results.

use std::collections::VecDeque;

/// One expected port interaction.
pub struct ExpectedCall<I, O, E> {
    /// Argument required for this interaction.
    pub input: I,
    /// Owned scripted output or modeled operation failure.
    pub result: Result<O, E>,
}

/// Script invocation failure.
#[derive(Debug, PartialEq, Eq)]
pub enum ScriptCallError<I, E> {
    /// No scripted interaction remains.
    Exhausted(I),
    /// Supplied input differed from the next expected interaction.
    Unexpected {
        /// Actual owned argument returned to the caller.
        actual: I,
        /// Number of matching calls already accepted.
        completed: usize,
    },
    /// Scripted service error returned for a matching call.
    Modeled(E),
}

/// Expected calls left after the operation under test.
pub struct UnconsumedCalls<I, O, E> {
    /// Remaining owned expectations.
    pub remaining: VecDeque<ExpectedCall<I, O, E>>,
}

/// Deterministic expected-call fake.
pub struct ScriptedPort<I, O, E> {
    pending: VecDeque<ExpectedCall<I, O, E>>,
    completed: usize,
}

impl<I: Eq, O, E> ScriptedPort<I, O, E> {
    /// Create a fake from an explicit ordered script.
    #[must_use]
    pub const fn new(pending: VecDeque<ExpectedCall<I, O, E>>) -> Self {
        Self {
            pending,
            completed: 0,
        }
    }

    /// Borrow the expected next argument.
    #[must_use]
    pub fn next_expected(&self) -> Option<&I> {
        self.pending.front().map(|step| &step.input)
    }

    /// Accept exactly a matching scripted call and return its modeled result.
    ///
    /// # Errors
    /// Returns unexpected input or exhausted script without changing expectations; matching errors are consumed as modeled outcomes.
    pub fn call(&mut self, input: I) -> Result<O, ScriptCallError<I, E>> {
        let Some(expected) = self.pending.front() else {
            return Err(ScriptCallError::Exhausted(input));
        };
        if expected.input != input {
            return Err(ScriptCallError::Unexpected {
                actual: input,
                completed: self.completed,
            });
        }
        let Some(step) = self.pending.pop_front() else {
            return Err(ScriptCallError::Exhausted(input));
        };
        self.completed = self.completed.saturating_add(1);
        step.result.map_err(ScriptCallError::Modeled)
    }

    /// Verify that every expected interaction was consumed.
    ///
    /// # Errors
    /// Returns the remaining ordered expectations if script was not fully executed.
    pub fn finish(self) -> Result<(), UnconsumedCalls<I, O, E>> {
        if self.pending.is_empty() {
            Ok(())
        } else {
            Err(UnconsumedCalls {
                remaining: self.pending,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_modeled_failure_from_interaction_mismatch() {
        let mut port = ScriptedPort::new(VecDeque::from([
            ExpectedCall {
                input: String::from("first"),
                result: Err("offline"),
            },
            ExpectedCall {
                input: String::from("second"),
                result: Ok(7),
            },
        ]));
        assert_eq!(
            port.call(String::from("wrong")),
            Err(ScriptCallError::Unexpected {
                actual: String::from("wrong"),
                completed: 0
            })
        );
        assert_eq!(port.next_expected().map(String::as_str), Some("first"));
        assert_eq!(
            port.call(String::from("first")),
            Err(ScriptCallError::Modeled("offline"))
        );
        assert_eq!(port.call(String::from("second")), Ok(7));
        assert!(port.finish().is_ok());
    }

    #[test]
    fn reports_extra_calls_and_unfulfilled_expectations_separately() {
        let mut empty = ScriptedPort::<u8, u8, ()>::new(VecDeque::new());
        assert_eq!(empty.call(9), Err(ScriptCallError::Exhausted(9)));
        let port = ScriptedPort::new(VecDeque::from([ExpectedCall {
            input: 1,
            result: Ok::<_, ()>(2),
        }]));
        let Err(failure) = port.finish() else {
            panic!("unfulfilled")
        };
        assert_eq!(failure.remaining.front().map(|entry| entry.input), Some(1));
    }
}

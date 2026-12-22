//! Answer handler calls from a scripted list of responses while recording inputs.

use std::collections::VecDeque;

/// A request-handler double that replays scripted results in order.
///
/// Every `handle` call records its input first, then pops the front
/// scripted response. Once the script runs out, every further call
/// returns a clone of the configured exhausted error, so an
/// unexpected extra call fails the same way every time instead of
/// panicking. Recorded inputs grow without bound, which is
/// acceptable for a test double but not for a production handler.
#[derive(Debug)]
pub struct FakeHandler<I, R, E> {
    responses: VecDeque<Result<R, E>>,
    exhausted_error: E,
    calls: Vec<I>,
}

impl<I, R, E: Clone> FakeHandler<I, R, E> {
    /// Creates a handler replaying `responses` front to back.
    ///
    /// After the last scripted response, every call returns a clone
    /// of `exhausted_error`.
    #[must_use]
    pub fn new(responses: Vec<Result<R, E>>, exhausted_error: E) -> Self {
        Self {
            responses: VecDeque::from(responses),
            exhausted_error,
            calls: Vec::new(),
        }
    }

    /// Records `input` and returns the next scripted result.
    ///
    /// # Errors
    /// Returns the next scripted error as written, or a clone of the
    /// exhausted error once no scripted response remains. The input
    /// is recorded in both cases.
    pub fn handle(&mut self, input: I) -> Result<R, E> {
        self.calls.push(input);
        match self.responses.pop_front() {
            Some(response) => response,
            None => Err(self.exhausted_error.clone()),
        }
    }

    /// Borrows every recorded input in call order.
    #[must_use]
    pub fn calls(&self) -> &[I] {
        &self.calls
    }

    /// Returns how many calls have been recorded.
    #[must_use]
    pub fn call_count(&self) -> usize {
        self.calls.len()
    }

    /// Returns how many scripted responses have not been consumed yet.
    #[must_use]
    pub fn remaining_responses(&self) -> usize {
        self.responses.len()
    }

    /// Returns whether every scripted response has been consumed.
    #[must_use]
    pub fn is_exhausted(&self) -> bool {
        self.responses.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_scripted_responses_front_to_back() {
        let mut handler: FakeHandler<&str, u32, &str> =
            FakeHandler::new(vec![Ok(1), Err("boom"), Ok(3)], "unscripted");
        assert_eq!(handler.remaining_responses(), 3);
        assert_eq!(handler.handle("first"), Ok(1));
        assert_eq!(handler.handle("second"), Err("boom"));
        assert_eq!(handler.handle("third"), Ok(3));
        assert_eq!(handler.remaining_responses(), 0);
        assert!(handler.is_exhausted());
    }

    #[test]
    fn exhausted_handler_repeats_the_exhausted_error() {
        let mut handler: FakeHandler<u8, u8, String> =
            FakeHandler::new(Vec::new(), String::from("no more script"));
        assert!(handler.is_exhausted());
        assert_eq!(handler.handle(1), Err(String::from("no more script")));
        assert_eq!(handler.handle(2), Err(String::from("no more script")));
        assert_eq!(handler.call_count(), 2);
        assert_eq!(handler.calls(), [1, 2]);
    }

    #[test]
    fn every_input_is_recorded_including_failed_calls() {
        let mut handler: FakeHandler<String, (), &str> =
            FakeHandler::new(vec![Err("scripted"), Ok(())], "unscripted");
        let _failed = handler.handle(String::from("bad"));
        let _passed = handler.handle(String::from("good"));
        let _extra = handler.handle(String::from("extra"));
        assert_eq!(handler.calls(), ["bad", "good", "extra"]);
        assert_eq!(handler.call_count(), 3);
    }

    #[test]
    fn new_handler_has_recorded_nothing() {
        let handler: FakeHandler<u8, u8, &str> = FakeHandler::new(vec![Ok(9)], "unscripted");
        assert_eq!(handler.calls(), &[] as &[u8]);
        assert_eq!(handler.call_count(), 0);
        assert_eq!(handler.remaining_responses(), 1);
        assert!(!handler.is_exhausted());
    }

    #[test]
    fn scripted_error_does_not_consume_later_responses() {
        let mut handler: FakeHandler<&str, u32, &str> =
            FakeHandler::new(vec![Err("first fails"), Ok(2)], "unscripted");
        assert_eq!(handler.handle("a"), Err("first fails"));
        assert_eq!(handler.remaining_responses(), 1);
        assert_eq!(handler.handle("b"), Ok(2));
        assert!(handler.is_exhausted());
        assert_eq!(handler.handle("c"), Err("unscripted"));
    }

    #[test]
    fn calls_borrow_does_not_consume_the_handler() {
        let mut handler: FakeHandler<u8, u8, &str> = FakeHandler::new(vec![Ok(1), Ok(2)], "none");
        assert_eq!(handler.handle(10), Ok(1));
        assert_eq!(handler.calls(), [10]);
        assert_eq!(handler.handle(20), Ok(2));
        assert_eq!(handler.calls(), [10, 20]);
    }
}

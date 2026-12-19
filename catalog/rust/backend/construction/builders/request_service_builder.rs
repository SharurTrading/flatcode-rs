//! Assemble a bounded synchronous request service with a compatible decoder and handler.

use std::num::NonZeroUsize;

/// The required byte limit has been supplied; a decoder is still needed.
pub struct RequestServiceBuilder {
    max_request_bytes: NonZeroUsize,
}

impl RequestServiceBuilder {
    /// Starts construction with a caller-selected maximum input length in bytes.
    #[must_use]
    pub fn new(max_request_bytes: NonZeroUsize) -> Self {
        Self { max_request_bytes }
    }

    /// Adds the required decoder and advances to the handler stage.
    pub fn with_decoder<D>(self, decoder: D) -> DecodedServiceBuilder<D> {
        DecodedServiceBuilder {
            max_request_bytes: self.max_request_bytes,
            decoder,
        }
    }
}

/// The decoder has been supplied; building now requires a compatible handler.
pub struct DecodedServiceBuilder<D> {
    max_request_bytes: NonZeroUsize,
    decoder: D,
}

impl<D> DecodedServiceBuilder<D> {
    /// Builds the service once the handler accepts the decoder's output type.
    pub fn build<H, Request, Reply, DecodeError, HandleError>(
        self,
        handler: H,
    ) -> RequestService<D, H>
    where
        D: FnMut(&[u8]) -> Result<Request, DecodeError>,
        H: FnMut(Request) -> Result<Reply, HandleError>,
    {
        RequestService {
            max_request_bytes: self.max_request_bytes,
            decoder: self.decoder,
            handler,
        }
    }
}

/// Distinct failure stages of a request.
#[derive(Debug, PartialEq, Eq)]
pub enum RequestFailure<D, H> {
    /// The input exceeds the configured byte limit.
    TooLarge {
        /// Number of bytes received.
        length: usize,
        /// Maximum permitted input length.
        limit: NonZeroUsize,
    },
    /// The decoder rejected the input.
    Decode(D),
    /// The handler rejected a decoded request.
    Handle(H),
}

/// A reusable synchronous service assembled only from a complete builder.
pub struct RequestService<D, H> {
    max_request_bytes: NonZeroUsize,
    decoder: D,
    handler: H,
}

impl<D, H> RequestService<D, H> {
    /// Dispatches an input whose length is at most the configured limit.
    ///
    /// The decoder and handler own all application-specific rules and effects.
    ///
    /// # Errors
    /// Oversized input runs neither stage. A decoder error skips the handler.
    /// A handler error is returned without retrying either stage.
    ///
    /// # Panics
    /// Panics in caller-provided stages propagate.
    pub fn serve<Request, Reply, DecodeError, HandleError>(
        &mut self,
        input: &[u8],
    ) -> Result<Reply, RequestFailure<DecodeError, HandleError>>
    where
        D: FnMut(&[u8]) -> Result<Request, DecodeError>,
        H: FnMut(Request) -> Result<Reply, HandleError>,
    {
        if input.len() > self.max_request_bytes.get() {
            return Err(RequestFailure::TooLarge {
                length: input.len(),
                limit: self.max_request_bytes,
            });
        }

        let request = (self.decoder)(input).map_err(RequestFailure::Decode)?;
        (self.handler)(request).map_err(RequestFailure::Handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn builds_from_compatible_stages_and_accepts_exact_byte_limit() {
        let mut service = RequestServiceBuilder::new(NonZeroUsize::new(2).expect("byte limit"))
            .with_decoder(|input: &[u8]| {
                std::str::from_utf8(input)
                    .map_err(|_| "invalid text")?
                    .parse::<u32>()
                    .map_err(|_| "invalid quantity")
            })
            .build(|quantity| Ok::<_, ()>(quantity * 3));

        assert_eq!(service.serve(b"12"), Ok(36));
        assert_eq!(service.serve(b"4"), Ok(12));
    }

    #[test]
    fn oversized_request_skips_both_stages() {
        let decoder_calls = Cell::new(0);
        let handler_calls = Cell::new(0);
        let mut service = RequestServiceBuilder::new(NonZeroUsize::MIN)
            .with_decoder(|_: &[u8]| {
                decoder_calls.set(decoder_calls.get() + 1);
                Ok::<_, ()>(())
            })
            .build(|()| {
                handler_calls.set(handler_calls.get() + 1);
                Ok::<_, ()>(())
            });

        assert_eq!(
            service.serve(b"ab"),
            Err(RequestFailure::TooLarge {
                length: 2,
                limit: NonZeroUsize::MIN,
            })
        );
        assert_eq!((decoder_calls.get(), handler_calls.get()), (0, 0));
        assert_eq!(service.serve(b""), Ok(()));
        assert_eq!((decoder_calls.get(), handler_calls.get()), (1, 1));
    }

    #[test]
    fn decode_failure_skips_handler_and_allows_subsequent_request() {
        let handler_calls = Cell::new(0);
        let mut service = RequestServiceBuilder::new(NonZeroUsize::MIN)
            .with_decoder(|input: &[u8]| input.first().copied().ok_or("missing byte"))
            .build(|byte| {
                handler_calls.set(handler_calls.get() + 1);
                Ok::<_, ()>(byte)
            });

        assert_eq!(
            service.serve(b""),
            Err(RequestFailure::Decode("missing byte"))
        );
        assert_eq!(handler_calls.get(), 0);
        assert_eq!(service.serve(b"x"), Ok(b'x'));
        assert_eq!(handler_calls.get(), 1);
    }

    #[test]
    fn handler_failure_is_reported_without_repeating_either_stage() {
        let decoder_calls = Cell::new(0);
        let handler_calls = Cell::new(0);
        let mut service = RequestServiceBuilder::new(NonZeroUsize::MIN)
            .with_decoder(|input: &[u8]| {
                decoder_calls.set(decoder_calls.get() + 1);
                Ok::<_, ()>(input.len())
            })
            .build(|_| {
                handler_calls.set(handler_calls.get() + 1);
                Err::<(), _>("out of stock")
            });

        assert_eq!(
            service.serve(b"x"),
            Err(RequestFailure::Handle("out of stock"))
        );
        assert_eq!((decoder_calls.get(), handler_calls.get()), (1, 1));
    }
}

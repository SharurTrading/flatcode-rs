//! Perform a fallible operation at a temporary seek position and explicitly restore the original position on normal return.

use std::io::{self, Seek, SeekFrom};

/// Failure entering, performing or leaving a temporary seek operation.
#[derive(Debug)]
pub enum SeekScopeError<T, E> {
    /// Cannot determine original stream position.
    Position(io::Error),
    /// Cannot move to target, with any additional restore failure.
    Target {
        /// Target seek error.
        cause: io::Error,
        /// Original-position restoration failure, if any.
        restore: Option<io::Error>,
    },
    /// Operation failed, with any additional restore failure.
    Operation {
        /// Original operation error.
        cause: E,
        /// Original-position restoration failure, if any.
        restore: Option<io::Error>,
    },
    /// Successful operation result with failure restoring the original position.
    Restore {
        /// Owned operation result.
        result: T,
        /// Original-position restoration error.
        cause: io::Error,
    },
}

fn seek_exact(stream: &mut impl Seek, position: u64) -> io::Result<()> {
    let actual = stream.seek(SeekFrom::Start(position))?;
    if actual != position {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

/// Execute at an alternate seek position and attempt explicit restoration.
///
/// # Errors
/// Reports both primary and restoration failures; a successful operation value remains recoverable if restoration fails.
pub fn with_seek_position<S: Seek, T, E>(
    stream: &mut S,
    target: u64,
    operation: impl FnOnce(&mut S) -> Result<T, E>,
) -> Result<T, SeekScopeError<T, E>> {
    let original = stream.stream_position().map_err(SeekScopeError::Position)?;
    if let Err(cause) = seek_exact(stream, target) {
        let restore = seek_exact(stream, original).err();
        return Err(SeekScopeError::Target { cause, restore });
    }
    let result = operation(stream);
    let restoration = seek_exact(stream, original);
    match (result, restoration) {
        (Ok(result), Ok(())) => Ok(result),
        (Ok(result), Err(cause)) => Err(SeekScopeError::Restore { result, cause }),
        (Err(cause), restored) => Err(SeekScopeError::Operation {
            cause,
            restore: restored.err(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_position_after_success_and_failure() {
        use std::io::Read;
        let mut stream = io::Cursor::new(b"abcd");
        stream.set_position(2);
        let result = with_seek_position(&mut stream, 0, |source| {
            let mut byte = [0];
            source.read_exact(&mut byte)?;
            Ok::<_, io::Error>(byte[0])
        });
        assert_eq!(result.expect("success"), b'a');
        assert_eq!(stream.position(), 2);
        let result = with_seek_position(&mut stream, 1, |_| Err::<(), _>("failed"));
        assert!(matches!(
            result,
            Err(SeekScopeError::Operation {
                cause: "failed",
                restore: None
            })
        ));
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn retains_successful_result_when_restoration_fails() {
        struct RestoreFails {
            position: u64,
        }
        impl Seek for RestoreFails {
            fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
                match target {
                    SeekFrom::Current(0) => Ok(self.position),
                    SeekFrom::Start(2) => {
                        self.position = 2;
                        Ok(2)
                    }
                    SeekFrom::Start(1) => Err(io::ErrorKind::PermissionDenied.into()),
                    _ => Err(io::ErrorKind::InvalidInput.into()),
                }
            }
        }
        let mut stream = RestoreFails { position: 1 };
        let result = with_seek_position(&mut stream, 2, |_| Ok::<_, ()>(String::from("read")));
        match result {
            Err(SeekScopeError::Restore { result, cause }) => {
                assert_eq!(result, "read");
                assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn retains_primary_and_restoration_failures() {
        struct RestoreFails;
        impl Seek for RestoreFails {
            fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
                match target {
                    SeekFrom::Current(0) => Ok(1),
                    SeekFrom::Start(2) => Ok(2),
                    _ => Err(io::ErrorKind::PermissionDenied.into()),
                }
            }
        }
        let result = with_seek_position(&mut RestoreFails, 2, |_| Err::<(), _>("read failed"));
        match result {
            Err(SeekScopeError::Operation {
                cause,
                restore: Some(restore),
            }) => {
                assert_eq!(cause, "read failed");
                assert_eq!(restore.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }
}

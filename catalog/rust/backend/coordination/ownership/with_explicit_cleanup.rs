//! Run a fallible operation followed by explicit fallible cleanup while preserving both outcomes and recoverable resource ownership.

/// Operation or cleanup failure, preserving successful output and recoverable resource when appropriate.
#[derive(Debug, PartialEq, Eq)]
pub enum CleanupFailure<T, R, E, C> {
    /// Operation failed, but cleanup succeeded.
    Operation(E),
    /// Operation succeeded and cleanup failed.
    Cleanup {
        /// Successful operation result.
        result: T,
        /// Original resource returned by cleanup.
        resource: R,
        /// Cleanup failure.
        cause: C,
    },
    /// Both operation and cleanup failed.
    Both {
        /// Original operation error.
        operation: E,
        /// Original resource returned by cleanup.
        resource: R,
        /// Cleanup failure.
        cleanup: C,
    },
}

/// Execute an operation then explicit cleanup on ordinary returns.
///
/// # Errors
/// Distinguishes operation failure, cleanup failure and simultaneous failures, preserving returned ownership.
pub fn with_explicit_cleanup<R, T, E, C>(
    mut resource: R,
    operation: impl FnOnce(&mut R) -> Result<T, E>,
    cleanup: impl FnOnce(R) -> Result<(), (R, C)>,
) -> Result<T, CleanupFailure<T, R, E, C>> {
    let operation_result = operation(&mut resource);
    let cleanup_result = cleanup(resource);
    match (operation_result, cleanup_result) {
        (Ok(result), Ok(())) => Ok(result),
        (Err(error), Ok(())) => Err(CleanupFailure::Operation(error)),
        (Ok(result), Err((resource, cause))) => Err(CleanupFailure::Cleanup {
            result,
            resource,
            cause,
        }),
        (Err(operation), Err((resource, cleanup))) => Err(CleanupFailure::Both {
            operation,
            resource,
            cleanup,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_runs_after_failed_operation() {
        let mut finalized = None;
        let result = with_explicit_cleanup(
            String::from("open"),
            |resource| {
                resource.push('!');
                Err::<(), _>("operation failed")
            },
            |resource| {
                finalized = Some(resource);
                Ok::<_, (String, ())>(())
            },
        );
        assert_eq!(result, Err(CleanupFailure::Operation("operation failed")));
        assert_eq!(finalized.as_deref(), Some("open!"));
    }

    #[test]
    fn cleanup_failure_preserves_successful_output_and_resource() {
        let result = with_explicit_cleanup(
            String::from("resource"),
            |value| Ok::<_, ()>(value.len()),
            |resource| Err((resource, "busy")),
        );
        assert_eq!(
            result,
            Err(CleanupFailure::Cleanup {
                result: 8,
                resource: String::from("resource"),
                cause: "busy"
            })
        );
    }

    #[test]
    fn both_failures_remain_visible() {
        let result = with_explicit_cleanup(
            4,
            |_| Err::<(), _>("operation"),
            |resource| Err((resource, "cleanup")),
        );
        assert_eq!(
            result,
            Err(CleanupFailure::Both {
                operation: "operation",
                resource: 4,
                cleanup: "cleanup"
            })
        );
    }
}

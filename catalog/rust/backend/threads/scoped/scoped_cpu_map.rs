//! Evaluate independent borrowed input records on a bounded number of scoped worker threads.

use std::{io, num::NonZeroUsize, thread};

/// Failure starting a thread, executing an item or joining a worker.
#[derive(Debug)]
pub enum ScopedMapError<E> {
    /// Operating system refused to start a worker.
    Spawn(io::Error),
    /// Worker failed on an original input position.
    Operation {
        /// Original item index.
        index: usize,
        /// Operation's own error.
        error: E,
    },
    /// A worker panicked in a build with unwinding enabled.
    Panicked,
}

/// Map borrowed input across scoped worker threads while retaining output order.
///
/// # Errors
/// Returns an error for thread startup failure, operation failure or worker panic in unwinding builds.
pub fn scoped_cpu_map<T: Sync, R: Send, E: Send>(
    inputs: &[T],
    workers: NonZeroUsize,
    operation: impl Fn(&T) -> Result<R, E> + Sync,
) -> Result<Vec<R>, ScopedMapError<E>> {
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    let chunk_size = inputs.len().div_ceil(workers.get());
    thread::scope(|scope| {
        let operation = &operation;
        let mut handles = Vec::new();
        let mut launch_failure = None;
        for (chunk_index, chunk) in inputs.chunks(chunk_size).enumerate() {
            let start = chunk_index.saturating_mul(chunk_size);
            let launched = thread::Builder::new().spawn_scoped(scope, move || {
                chunk
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        operation(value).map_err(|error| ScopedMapError::Operation {
                            index: start.saturating_add(index),
                            error,
                        })
                    })
                    .collect::<Result<Vec<R>, _>>()
            });
            match launched {
                Ok(handle) => handles.push(handle),
                Err(error) => {
                    launch_failure = Some(ScopedMapError::Spawn(error));
                    break;
                }
            }
        }
        let mut output = Vec::with_capacity(inputs.len());
        let mut failure = launch_failure;
        for handle in handles {
            match handle.join() {
                Ok(Ok(chunk)) => output.extend(chunk),
                Ok(Err(error)) => {
                    if failure.is_none() {
                        failure = Some(error);
                    }
                }
                Err(_) => {
                    if failure.is_none() {
                        failure = Some(ScopedMapError::Panicked);
                    }
                }
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(output),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_input_order_and_borrows_data() {
        let data = [
            String::from("one"),
            String::from("three"),
            String::from("two"),
        ];
        assert_eq!(
            scoped_cpu_map(
                &data,
                NonZeroUsize::new(2).expect("positive"),
                |value| Ok::<_, ()>(value.len())
            )
            .expect("success"),
            [3, 5, 3]
        );
        assert_eq!(data[0], "one");
    }

    #[test]
    fn reports_original_failed_position() {
        let result = scoped_cpu_map(
            &[1, 2, 3],
            NonZeroUsize::new(2).expect("positive"),
            |value| {
                if *value == 2 {
                    Err("failed")
                } else {
                    Ok(*value)
                }
            },
        );
        assert!(matches!(
            result,
            Err(ScopedMapError::Operation {
                index: 1,
                error: "failed"
            })
        ));
    }

    #[test]
    fn supports_empty_input() {
        let result = scoped_cpu_map::<u8, u8, ()>(&[], NonZeroUsize::MIN, |_| panic!("no input"));
        assert_eq!(result.expect("empty"), Vec::<u8>::new());
    }
}

//! Reusable ordered processing stages that retain the failing stage's input.

type Stage<'a, T, E> = Box<dyn FnMut(T) -> Result<T, RejectedStage<T, E>> + 'a>;

/// Failure from one stage, with its recoverable input.
#[derive(Debug, PartialEq, Eq)]
pub struct RejectedStage<T, E> {
    /// Value that reached the failing stage.
    pub input: T,
    /// Reason for rejection.
    pub error: E,
}

/// A pipeline rejection identifying the stage at which execution stopped.
#[derive(Debug, PartialEq, Eq)]
pub struct PipelineFailure<T, E> {
    /// Zero-based index of the failing stage.
    pub stage: usize,
    /// Rejection from that stage.
    pub rejection: RejectedStage<T, E>,
}

/// An ordered pipeline of heterogeneous, synchronous stages sharing a value type.
///
/// Each stage owns its input and must recover that input if it fails. Earlier
/// successful transformations and external effects are retained on failure.
/// Stages may borrow state that outlives the pipeline.
pub struct StagePipeline<'a, T, E> {
    stages: Vec<Stage<'a, T, E>>,
}

impl<T, E> Default for StagePipeline<'_, T, E> {
    fn default() -> Self {
        Self { stages: Vec::new() }
    }
}

impl<'a, T, E> StagePipeline<'a, T, E> {
    /// Creates a pipeline with no stages.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a stage to execute after all existing stages.
    pub fn push(&mut self, stage: impl FnMut(T) -> Result<T, RejectedStage<T, E>> + 'a) {
        self.stages.push(Box::new(stage));
    }

    /// Runs each stage on the previous stage's output, in append order.
    ///
    /// # Errors
    /// Returns the failing stage's index, recovered input and reason; later
    /// stages are not invoked.
    ///
    /// # Panics
    /// Propagates panics from caller-provided stages.
    pub fn run(&mut self, mut value: T) -> Result<T, PipelineFailure<T, E>> {
        for (stage, process) in self.stages.iter_mut().enumerate() {
            value = process(value).map_err(|rejection| PipelineFailure { stage, rejection })?;
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn stages_consume_each_previous_output_in_order() {
        let mut pipeline = StagePipeline::<String, ()>::new();
        pipeline.push(|mut name| {
            name.push_str(" report");
            Ok(name)
        });
        pipeline.push(|name| Ok(name.to_uppercase()));

        assert_eq!(
            pipeline.run(String::from("daily")),
            Ok(String::from("DAILY REPORT"))
        );
    }

    #[test]
    fn failure_preserves_value_at_rejected_stage_and_skips_remaining_work() {
        let later_calls = Cell::new(false);
        let mut pipeline = StagePipeline::<String, &str>::new();
        pipeline.push(|mut name| {
            name.push_str(" report");
            Ok(name)
        });
        pipeline.push(|input| {
            Err(RejectedStage {
                input,
                error: "invalid report",
            })
        });
        pipeline.push(|name| {
            later_calls.set(true);
            Ok(name)
        });

        assert_eq!(
            pipeline.run(String::from("daily")),
            Err(PipelineFailure {
                stage: 1,
                rejection: RejectedStage {
                    input: String::from("daily report"),
                    error: "invalid report",
                },
            })
        );
        assert!(!later_calls.get());
    }

    #[test]
    fn empty_pipeline_returns_the_original_allocation() {
        let mut pipeline = StagePipeline::<String, ()>::new();
        let input = String::from("daily");
        let allocation = input.as_ptr();

        let output = pipeline.run(input);
        assert!(matches!(output, Ok(ref name)
            if name == "daily" && name.as_ptr() == allocation));
    }

    #[test]
    fn rejected_input_can_be_retried_by_stateful_stages() {
        let mut reject = true;
        let mut pipeline = StagePipeline::<&str, &str>::new();
        pipeline.push(move |input| {
            if std::mem::take(&mut reject) {
                Err(RejectedStage {
                    input,
                    error: "temporarily unavailable",
                })
            } else {
                Ok(input)
            }
        });

        let result = pipeline.run("daily");
        assert_eq!(
            result,
            Err(PipelineFailure {
                stage: 0,
                rejection: RejectedStage {
                    input: "daily",
                    error: "temporarily unavailable",
                },
            })
        );
        let failure = result.expect_err("first attempt should fail");
        assert_eq!(pipeline.run(failure.rejection.input), Ok("daily"));
    }
}

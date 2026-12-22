//! Validating, named-stage builder for a stage pipeline.

use crate::stage_pipeline::{RejectedStage, StagePipeline};
use std::fmt;
use std::marker::PhantomData;

/// A pipeline cannot be built from zero stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyPipeline;

impl fmt::Display for EmptyPipeline {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("pipeline needs at least one stage")
    }
}

impl std::error::Error for EmptyPipeline {}

type BoxedStage<'a, T, E> = Box<dyn FnMut(T) -> Result<T, RejectedStage<T, E>> + 'a>;

/// Collects named stages in order and builds a [`StagePipeline`].
///
/// Unlike `StagePipeline` itself, which happily runs zero stages and
/// returns its input, this builder refuses to finish an empty pipeline:
/// a pipeline assembled from configuration almost always means at least
/// one stage, and an empty one signals a wiring mistake. Stage names
/// are caller labels kept for inspection before building; they may
/// repeat, and the built pipeline reports failures by stage index.
pub struct StagedPipelineBuilder<'a, T: 'a, E: 'a> {
    stages: Vec<(&'static str, BoxedStage<'a, T, E>)>,
    marker: PhantomData<fn(T) -> E>,
}

impl<T, E> Default for StagedPipelineBuilder<'_, T, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T: 'a, E: 'a> StagedPipelineBuilder<'a, T, E> {
    /// Creates a builder with no stages.
    #[must_use]
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            marker: PhantomData,
        }
    }

    /// Appends a named stage to run after every stage added so far.
    ///
    /// Takes and returns `self` so calls chain into [`Self::finish`].
    #[must_use]
    pub fn stage(
        mut self,
        name: &'static str,
        stage: impl FnMut(T) -> Result<T, RejectedStage<T, E>> + 'a,
    ) -> Self {
        self.stages.push((name, Box::new(stage)));
        self
    }

    /// Returns the stage names in execution order.
    #[must_use]
    pub fn stage_names(&self) -> Vec<&'static str> {
        self.stages.iter().map(|(name, _)| *name).collect()
    }

    /// Returns the number of stages collected.
    #[must_use]
    pub fn len(&self) -> usize {
        self.stages.len()
    }

    /// Returns whether no stages have been collected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// Builds the runnable pipeline from the collected stages.
    ///
    /// # Errors
    /// Returns [`EmptyPipeline`] when no stage was added.
    pub fn finish(self) -> Result<StagePipeline<'a, T, E>, EmptyPipeline> {
        if self.stages.is_empty() {
            return Err(EmptyPipeline);
        }
        let mut pipeline = StagePipeline::new();
        for (_name, stage) in self.stages {
            pipeline.push(stage);
        }
        Ok(pipeline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage_pipeline::PipelineFailure;

    #[test]
    fn empty_builder_refuses_to_finish() {
        let builder: StagedPipelineBuilder<'_, String, ()> = StagedPipelineBuilder::new();
        assert!(builder.is_empty());
        assert!(matches!(builder.finish(), Err(EmptyPipeline)));
        assert!(EmptyPipeline.to_string().contains("at least one stage"));
    }

    #[test]
    fn stages_run_in_the_order_they_were_added() {
        let mut pipeline = StagedPipelineBuilder::<String, ()>::new()
            .stage("suffix", |mut name| {
                name.push_str(" report");
                Ok(name)
            })
            .stage("shout", |name| Ok(name.to_uppercase()))
            .finish()
            .expect("two stages build");
        assert_eq!(
            pipeline.run("daily".to_owned()),
            Ok("DAILY REPORT".to_owned())
        );
    }

    #[test]
    fn stage_names_track_insertion_order() {
        let builder = StagedPipelineBuilder::<u32, ()>::new()
            .stage("double", |value| Ok(value * 2))
            .stage("increment", |value| Ok(value + 1));
        assert_eq!(builder.stage_names(), vec!["double", "increment"]);
        assert_eq!(builder.len(), 2);
        assert!(!builder.is_empty());
    }

    #[test]
    fn built_pipeline_stops_at_the_failing_stage_index() {
        let mut pipeline = StagedPipelineBuilder::<String, &str>::new()
            .stage("suffix", |mut name| {
                name.push_str(" report");
                Ok(name)
            })
            .stage("reject", |input| {
                Err(RejectedStage {
                    input,
                    error: "invalid report",
                })
            })
            .finish()
            .expect("two stages build");
        assert_eq!(
            pipeline.run("daily".to_owned()),
            Err(PipelineFailure {
                stage: 1,
                rejection: RejectedStage {
                    input: "daily report".to_owned(),
                    error: "invalid report",
                },
            })
        );
    }

    #[test]
    fn single_stage_pipeline_builds_and_runs() {
        let mut pipeline = StagedPipelineBuilder::<u32, ()>::new()
            .stage("only", |value| Ok(value + 1))
            .finish()
            .expect("one stage builds");
        assert_eq!(pipeline.run(1), Ok(2));
        assert_eq!(pipeline.run(41), Ok(42));
    }

    #[test]
    fn duplicate_stage_names_are_allowed_labels() {
        let mut pipeline = StagedPipelineBuilder::<u32, ()>::new()
            .stage("step", |value| Ok(value + 1))
            .stage("step", |value| Ok(value * 10))
            .finish()
            .expect("duplicate labels still build");
        assert_eq!(pipeline.run(1), Ok(20));
    }
}

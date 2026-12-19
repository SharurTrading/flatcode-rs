//! Observable phase outcomes for a desktop background workflow.
use eframe::egui::{Label, RichText, Ui};
/// Caller-observed phase outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// Not yet run.
    Waiting,
    /// Currently active.
    Running,
    /// Completed successfully.
    Complete,
    /// Failed.
    Failed,
}
/// Named phase and its current status.
#[derive(Clone, Copy, Debug)]
pub struct WorkflowStep<'a> {
    /// Phase label.
    pub label: &'a str,
    /// Current state.
    pub state: StepState,
    /// Additional details.
    pub detail: &'a str,
}
/// Displays every step in source order and counts only successful completions.
pub fn workflow_steps(ui: &mut Ui, steps: &[WorkflowStep<'_>]) {
    let complete = steps
        .iter()
        .filter(|step| step.state == StepState::Complete)
        .count();
    let total = steps.len();
    ui.label(RichText::new(format!("{complete} of {total} complete")).weak());
    for step in steps {
        let (label, color) = match step.state {
            StepState::Waiting => ("Waiting", ui.visuals().weak_text_color()),
            StepState::Running => ("Running", ui.visuals().hyperlink_color),
            StepState::Complete => ("Complete", ui.visuals().text_color()),
            StepState::Failed => ("Failed", ui.visuals().error_fg_color),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(label).small().color(color));
            ui.label(RichText::new(step.label).strong());
        });
        if !step.detail.is_empty() {
            ui.add(Label::new(step.detail).wrap());
        }
        ui.separator();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn failed_and_waiting_steps_are_excluded_from_completed_count() {
        let steps = [
            WorkflowStep {
                label: "Read",
                state: StepState::Complete,
                detail: "",
            },
            WorkflowStep {
                label: "Validate",
                state: StepState::Failed,
                detail: "Missing field",
            },
            WorkflowStep {
                label: "Save",
                state: StepState::Waiting,
                detail: "",
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            workflow_steps(ui, &steps);
        });
        output.textures_delta.clear();
        for label in ["1 of 3 complete", "Failed", "Missing field", "Waiting"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()==label))
            );
        }
    }
}

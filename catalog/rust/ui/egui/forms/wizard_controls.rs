//! Step navigation that reflects current validation.
use crate::wizard_progress::{AdvanceStep, WizardProgress};
use eframe::egui::{Button, RichText, Ui};
/// Result of displaying a wizard's controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardEvent {
    /// No navigation.
    None,
    /// Moved backward.
    Back,
    /// Moved forward.
    Next,
    /// Completed final validation.
    Finish,
}
/// Displays current step, Back, and validation-gated Next or Finish.
pub fn wizard_controls(ui: &mut Ui, progress: &mut WizardProgress, valid: bool) -> WizardEvent {
    let index = progress.index().saturating_add(1);
    let steps = progress.steps();
    let mut event = WizardEvent::None;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Step {index} of {steps}")).weak());
        if ui.add_enabled(index > 1, Button::new("Back")).clicked() && progress.retreat() {
            event = WizardEvent::Back;
        }
        if ui
            .add_enabled(
                valid,
                Button::new(if index == steps.get() {
                    "Finish"
                } else {
                    "Next"
                }),
            )
            .clicked()
        {
            event = match progress.advance(valid) {
                AdvanceStep::Blocked => WizardEvent::None,
                AdvanceStep::Advanced => WizardEvent::Next,
                AdvanceStep::Completed => WizardEvent::Finish,
            };
        }
    });
    event
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    use std::num::NonZeroUsize;
    #[test]
    fn final_step_displays_finish_and_invalid_state_does_not_advance() {
        let mut progress = WizardProgress::new(NonZeroUsize::MIN);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(wizard_controls(ui, &mut progress, false), WizardEvent::None);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Finish"))
        );
        assert_eq!(progress.index(), 0);
    }
}

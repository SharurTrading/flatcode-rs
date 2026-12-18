//! Explicit confirmation for a host action, with a safe default focus.

use eframe::egui::{Id, Label, RichText, Ui};

use crate::form_dialog::{
    DialogDecision, DialogTone, FormContent, FormDialogState, FormDialogView, form_dialog,
};

/// Confirmation prompt, consequence and action text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfirmPrompt<'a> {
    /// Question or action heading.
    pub title: &'a str,
    /// Description of what will happen if accepted.
    pub consequence: &'a str,
    /// Explicit confirm action.
    pub confirm: &'a str,
    /// Whether the action needs destructive emphasis.
    pub tone: DialogTone,
}

/// Presents an explicit confirmation and returns the user's decision.
///
/// Cancel receives initial keyboard focus; Escape and outside dismissal
/// never imply confirmation. Application actions remain with the host.
pub fn confirm_dialog(
    ui: &mut Ui,
    id: Id,
    state: &mut FormDialogState,
    prompt: ConfirmPrompt<'_>,
) -> Option<DialogDecision> {
    form_dialog(
        ui,
        id,
        state,
        FormDialogView {
            title: prompt.title,
            submit: prompt.confirm,
            cancel: "Cancel",
            tone: prompt.tone,
        },
        |ui| {
            ui.add(Label::new(RichText::new(prompt.consequence)).wrap());
            FormContent {
                value: (),
                can_submit: true,
            }
        },
    )
    .decision
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn enter_defaults_to_cancel_for_destructive_action() {
        let ctx = Context::default();
        let mut state = FormDialogState::default();
        state.open();
        let prompt = ConfirmPrompt {
            title: "Remove record?",
            consequence: "This removes the selected record.",
            confirm: "Remove",
            tone: DialogTone::Destructive,
        };
        let mut result = None;
        let enter = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [(vec![], None), (vec![enter], Some(DialogDecision::Cancel))] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| result = confirm_dialog(ui, Id::unique("confirm"), &mut state, prompt),
            )
            .textures_delta
            .clear();
            assert_eq!(result, expected);
        }
        assert!(!state.is_open());
    }
}

//! A modal form shell with host-supplied validation and explicit completion.

use eframe::egui::{Button, Frame, Id, Modal, RichText, ScrollArea, Ui};

/// Persistent visibility and initial focus state for a dialog.
#[derive(Debug, Default)]
pub struct FormDialogState {
    open: bool,
    focus_requested: bool,
}

impl FormDialogState {
    /// Open the dialog and request its initial safe focus.
    pub const fn open(&mut self) {
        self.open = true;
        self.focus_requested = true;
    }

    /// Close the dialog explicitly.
    pub const fn close(&mut self) {
        self.open = false;
        self.focus_requested = false;
    }

    /// Whether the dialog is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }
}

/// Visual emphasis for the submit action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogTone {
    /// Routine form action.
    Normal,
    /// A potentially destructive operation.
    Destructive,
}

/// Title and action labels for the form shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormDialogView<'a> {
    /// Dialog title.
    pub title: &'a str,
    /// Submit action text.
    pub submit: &'a str,
    /// Cancel action text.
    pub cancel: &'a str,
    /// Submit action emphasis.
    pub tone: DialogTone,
}

/// Form slot result, including current submission validity.
pub struct FormContent<R> {
    /// Host result from rendering the form body.
    pub value: R,
    /// Whether submission is currently available.
    pub can_submit: bool,
}

/// The host-handled dialog completion request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogDecision {
    /// Submit the current form.
    Submit,
    /// Dismiss without submitting.
    Cancel,
}

/// Response for the current modal pass.
pub struct FormDialogResponse<R> {
    /// Content slot result, present only when rendered.
    pub content: Option<R>,
    /// Completion request, if any.
    pub decision: Option<DialogDecision>,
}

/// Shows an open form dialog using the current host UI style.
///
/// Content determines submit availability in the same frame. Cancel is
/// initially focused. Escape and backdrop dismissal emit Cancel. The host
/// owns form fields and interprets the decision; this widget performs no
/// application action.
pub fn form_dialog<R>(
    ui: &mut Ui,
    id: Id,
    state: &mut FormDialogState,
    view: FormDialogView<'_>,
    content: impl FnOnce(&mut Ui) -> FormContent<R>,
) -> FormDialogResponse<R> {
    if !state.open {
        return FormDialogResponse {
            content: None,
            decision: None,
        };
    }
    let style = ui.style().clone();
    let response = Modal::new(id)
        .frame(Frame::popup(&style))
        .show(ui.ctx(), |ui| {
            ui.set_style(style);
            ui.set_width(
                ui.ctx()
                    .content_rect()
                    .width()
                    .mul_add(0.8, 0.0)
                    .clamp(140.0, 460.0),
            );
            ui.heading(view.title);
            ui.separator();
            let content = ScrollArea::vertical()
                .max_height(ui.ctx().content_rect().height().mul_add(0.55, 0.0))
                .show(ui, content)
                .inner;
            ui.separator();
            let decision = ui
                .horizontal_wrapped(|ui| {
                    let cancel = ui.button(view.cancel);
                    if state.focus_requested {
                        cancel.request_focus();
                        state.focus_requested = false;
                    }
                    let mut label = RichText::new(view.submit).strong();
                    if view.tone == DialogTone::Destructive {
                        label = label.color(ui.visuals().error_fg_color);
                    }
                    let submit =
                        ui.add_enabled(content.can_submit, Button::new(label).selected(true));
                    if cancel.clicked() {
                        Some(DialogDecision::Cancel)
                    } else if submit.clicked() {
                        Some(DialogDecision::Submit)
                    } else {
                        None
                    }
                })
                .inner;
            (content.value, decision)
        });
    let decision = response
        .inner
        .1
        .or_else(|| response.should_close().then_some(DialogDecision::Cancel));
    let (value, _) = response.inner;
    if decision.is_some() {
        state.close();
    }
    FormDialogResponse {
        content: Some(value),
        decision,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn closed_dialog_hides_content_and_escape_cancels_open_dialog() {
        let ctx = Context::default();
        let mut state = FormDialogState::default();
        let view = FormDialogView {
            title: "Edit",
            submit: "Save",
            cancel: "Cancel",
            tone: DialogTone::Normal,
        };
        ctx.run_ui(RawInput::default(), |ui| {
            assert!(
                form_dialog(ui, Id::unique("form"), &mut state, view, |_| FormContent {
                    value: 1,
                    can_submit: true
                })
                .content
                .is_none()
            );
        })
        .textures_delta
        .clear();
        state.open();
        let mut decision = None;
        for (events, expected) in [
            (vec![], None),
            (
                vec![Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                Some(DialogDecision::Cancel),
            ),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response =
                        form_dialog(ui, Id::unique("form"), &mut state, view, |_| FormContent {
                            value: 2,
                            can_submit: false,
                        });
                    assert_eq!(response.content, Some(2));
                    decision = response.decision;
                },
            )
            .textures_delta
            .clear();
            assert_eq!(decision, expected);
        }
        assert!(!state.is_open());
    }
}

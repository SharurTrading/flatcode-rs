//! Confirmation of a particular dirty document's closure.
use crate::close_guard::{CloseChoice, CloseGuard, CloseRequest};
use eframe::egui::{Context, Id, Modal, RichText};
/// Renders a pending close decision; Escape and outside dismissal cancel it.
pub fn document_close_dialog(
    ctx: &Context,
    id: Id,
    document: &str,
    guard: &mut CloseGuard,
) -> CloseRequest {
    let Some(pending) = guard.pending() else {
        return CloseRequest::None;
    };
    let modal = Modal::new(id.with(pending)).show(ctx, |ui| {
        ui.label(RichText::new("Unsaved changes").strong().size(17.0));
        ui.label(format!("Save changes to {document} before closing?"));
        ui.separator();
        let mut choice = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Cancel").clicked() {
                choice = Some(CloseChoice::Cancel);
            }
            if ui.button("Discard changes").clicked() {
                choice = Some(CloseChoice::Discard);
            }
            if ui.button("Save").clicked() {
                choice = Some(CloseChoice::Save);
            }
        });
        choice
    });
    let choice = modal
        .inner
        .or_else(|| modal.should_close().then_some(CloseChoice::Cancel));
    choice.map_or(CloseRequest::None, |choice| guard.resolve(pending, choice))
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers, RawInput};
    #[test]
    fn escape_cancels_dirty_close_without_save_or_discard() {
        let ctx = Context::default();
        let mut guard = CloseGuard::default();
        guard.request(88, true);
        ctx.run_ui(RawInput::default(), |ui| {
            assert_eq!(
                document_close_dialog(ui.ctx(), Id::unique("close"), "main.rs", &mut guard),
                CloseRequest::None
            );
        })
        .textures_delta
        .clear();
        assert_eq!(guard.pending(), Some(88));
        ctx.run_ui(
            RawInput {
                events: vec![Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| {
                assert_eq!(
                    document_close_dialog(ui.ctx(), Id::unique("close"), "main.rs", &mut guard),
                    CloseRequest::None
                );
            },
        )
        .textures_delta
        .clear();
        assert_eq!(guard.pending(), None);
    }
}

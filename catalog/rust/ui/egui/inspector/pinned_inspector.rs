//! Detail inspector that can follow selection or stay pinned.
use crate::pinned_inspection::PinnedInspection;
use eframe::egui::{RichText, Ui};
/// Displays the current pin state and calls content only when a target exists.
pub fn pinned_inspector<R>(
    ui: &mut Ui,
    state: &mut PinnedInspection,
    title: &str,
    content: impl FnOnce(&mut Ui, u64) -> R,
) -> Option<R> {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        let pinned = state.is_pinned();
        if ui
            .add_enabled(
                state.current().is_some(),
                eframe::egui::Button::new(if pinned { "Unpin" } else { "Pin" }),
            )
            .clicked()
        {
            if pinned {
                state.unpin();
            } else {
                state.pin();
            }
        }
    });
    ui.separator();
    if let Some(id) = state.current() {
        Some(content(ui, id))
    } else {
        ui.label(RichText::new("Select an item to inspect").weak());
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn pinned_content_receives_original_target_after_live_selection_changes() {
        let mut state = PinnedInspection::default();
        state.follow(Some(1));
        state.pin();
        state.follow(Some(2));
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(
                pinned_inspector(ui, &mut state, "Details", |ui, id| {
                    ui.label("Record 1");
                    id
                }),
                Some(1)
            );
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Unpin"))
        );
    }
}

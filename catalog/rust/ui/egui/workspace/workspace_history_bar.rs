//! Compact history navigation for desktop chrome.
use crate::location_history::LocationHistory;
use eframe::egui::{Button, Label, Ui};
/// Shows backward and forward controls with the current location.
///
/// Returns a borrowed destination only on successful navigation.
pub fn workspace_history_bar<'a, T: PartialEq>(
    ui: &mut Ui,
    history: &'a mut LocationHistory<T>,
    label: impl Fn(&T) -> &str,
) -> Option<&'a T> {
    let mut moved = false;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(history.can_back(), Button::new("←"))
            .on_hover_text("Back")
            .clicked()
        {
            moved = history.back().is_some();
        }
        if ui
            .add_enabled(history.can_forward(), Button::new("→"))
            .on_hover_text("Forward")
            .clicked()
        {
            moved = history.forward().is_some() || moved;
        }
        if let Some(current) = history.current() {
            ui.add(Label::new(label(current)).truncate());
        }
    });
    if moved { history.current() } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    use std::num::NonZeroUsize;
    #[test]
    fn shows_current_location_without_emitting_idle_navigation() {
        let mut history = LocationHistory::new("src/main.rs", NonZeroUsize::new(3).unwrap());
        history.visit("src/lib.rs");
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(workspace_history_bar(ui, &mut history, |path| path), None);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="src/lib.rs"))
        );
        assert_eq!(history.current(), Some(&"src/lib.rs"));
    }
}

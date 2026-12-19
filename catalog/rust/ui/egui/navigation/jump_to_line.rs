//! Keyboard or button activation of a validated source line.
use eframe::egui::{Button, Key, RichText, TextEdit, Ui};
use std::num::NonZeroUsize;
/// Displays a line number field and emits a valid one-based line on activation.
pub fn jump_to_line(ui: &mut Ui, input: &mut String, lines: NonZeroUsize) -> Option<usize> {
    let response = ui.add(TextEdit::singleline(input).hint_text("Line number"));
    let candidate = input
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|line| (1..=lines.get()).contains(line));
    let enter = response.lost_focus() && ui.input(|state| state.key_pressed(Key::Enter));
    let activate = ui
        .add_enabled(candidate.is_some(), Button::new("Go to line"))
        .clicked()
        || enter;
    if candidate.is_none() {
        ui.label(RichText::new(format!("Enter a line from 1 to {lines}")).weak());
    }
    if activate { candidate } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn out_of_bounds_value_is_retained_and_explained() {
        let mut input = "0".to_owned();
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(
                jump_to_line(ui, &mut input, NonZeroUsize::new(12).unwrap()),
                None
            );
        });
        output.textures_delta.clear();
        assert_eq!(input, "0");
        assert!(output.shapes.iter().any(
            |s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Enter a line from 1 to 12")
        ));
    }
}

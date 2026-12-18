//! Elevated content section with a heading and caller-owned content.

use eframe::egui::{Frame, Label, RichText, Stroke, Ui};

/// Displays a full-width content card and returns the content slot's value.
///
/// The frame uses the current style and grows with its contents. The caller
/// selects the card's surrounding layout and handles interactions inside it.
pub fn section_card<R>(
    ui: &mut Ui,
    title: &str,
    description: &str,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let fill = ui.visuals().window_fill;
    let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(10)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(Label::new(RichText::new(title).strong().size(16.0)).wrap());
            if !description.is_empty() {
                ui.add(Label::new(RichText::new(description).small().weak()).wrap());
            }
            ui.add_space(10.0);
            content(ui)
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};

    #[test]
    fn returns_slot_value_and_renders_content_with_rounded_border() {
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            let expected = ui.available_width();
            assert_eq!(
                section_card(ui, "Evidence", "Checks", |ui| {
                    assert!(ui.available_width() <= expected);
                    ui.label("Result");
                    19
                }),
                19
            );
        });
        output.textures_delta.clear();
        assert!(output.shapes.iter().any(
            |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == "Result")
        ));
        assert!(
            output.shapes.iter().any(
                |item| matches!(&item.shape, Shape::Rect(rect) if rect.corner_radius.nw == 10)
            )
        );
    }
}

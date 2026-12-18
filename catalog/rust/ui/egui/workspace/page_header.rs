//! A spacious content heading and action slot for desktop pages.

use eframe::egui::{Label, RichText, Ui};

/// Renders the main page title, supporting description and actions.
///
/// The action slot receives the full remaining width on its own row so
/// the header remains legible on a narrower canvas.
pub fn page_header<R>(
    ui: &mut Ui,
    title: &str,
    description: &str,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.add_space(8.0);
    ui.add(Label::new(RichText::new(title).size(28.0).strong()).wrap());
    if !description.is_empty() {
        ui.add(Label::new(RichText::new(description).weak().size(14.0)).wrap());
    }
    ui.add_space(8.0);
    let result = actions(ui);
    ui.add_space(10.0);
    ui.separator();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};

    #[test]
    fn returns_action_value_and_fits_narrow_width() {
        let mut returned = 0;
        let mut output = Context::default().run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(180.0, 260.0))),
                ..Default::default()
            },
            |ui| {
                returned = page_header(
                    ui,
                    "A long page heading",
                    "Details wrap at a narrow width",
                    |ui| {
                        let response = ui.button("Create");
                        assert!(response.rect.right() <= 180.0);
                        4
                    },
                );
            },
        );
        output.textures_delta.clear();
        assert_eq!(returned, 4);
        assert!(output.shapes.iter().any(|item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == "A long page heading")));
    }
}

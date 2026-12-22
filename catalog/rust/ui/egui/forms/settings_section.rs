//! Grouped settings section container with modified-count badge and reset action.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{Button, CornerRadius, Frame, Id, Label, Margin, RichText, Stroke, Ui};

/// Renders a clean bordered settings group with deterministic ID scoping,
/// wrapping heading and description, modified-count pill and section reset trigger.
/// Returns `true` when the user activates Reset section.
pub fn settings_section(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    title: &str,
    description: Option<&str>,
    modified_count: usize,
    content: impl FnOnce(&mut Ui),
) -> bool {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut reset = false;

    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).strong().size(14.0).color(palette.text));
            if modified_count > 0 {
                Frame::new()
                    .fill(palette.selected)
                    .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(7, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("{modified_count} modified"))
                                .size(11.0)
                                .color(palette.accent),
                        );
                    });
                if ui
                    .add(
                        Button::new(
                            RichText::new("Reset section")
                                .size(11.5)
                                .color(palette.muted),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    reset = true;
                }
            }
        });
        if let Some(desc) = description {
            ui.add(Label::new(RichText::new(desc).size(12.0).color(palette.muted)).wrap());
        }
        ui.add_space(4.0);
        Frame::new()
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                content(ui);
            });
    });

    reset
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape, vec2};

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn hides_badge_at_zero_and_emits_reset_when_activated() {
        let ctx = Context::default();
        let draw = |count, events| {
            let mut reset = false;
            let mut body_ran = false;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(460.0, 180.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    reset = settings_section(
                        ui,
                        Id::unique("sec_test"),
                        WorkbenchTheme::Light,
                        "Appearance",
                        Some("Theme and density preferences."),
                        count,
                        |ui| {
                            body_ran = true;
                            ui.label("Body");
                        },
                    );
                },
            );
            out.textures_delta.clear();
            let texts: Vec<String> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            (reset, body_ran, texts)
        };

        let (reset0, ran0, texts0) = draw(0, vec![]);
        assert!(!reset0 && ran0);
        assert!(!texts0.iter().any(|t| t == "Reset section"));

        let (_, ran2, texts2) = draw(2, vec![]);
        assert!(ran2);
        assert!(texts2.iter().any(|t| t == "2 modified"));
        assert!(texts2.iter().any(|t| t == "Reset section"));

        let _ = draw(2, vec![key_press(Key::Tab)]);
        let (reset2, _, _) = draw(2, vec![key_press(Key::Enter)]);
        assert!(reset2);
    }
}

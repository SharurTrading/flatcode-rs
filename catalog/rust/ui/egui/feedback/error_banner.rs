//! Structured recoverable error banner with optional detail disclosure.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Button, CollapsingHeader, CornerRadius, Frame, Id, Label, Margin, RichText, Stroke, Ui,
};

/// User action emitted by [`error_banner`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorBannerEvent {
    /// Caller should retry the failed operation.
    Retry,
    /// Caller should clear or dismiss the error state.
    Dismiss,
}

/// Renders a restrained error banner preserving readable contrast in both light
/// and dark themes, wrapping cleanly at narrow widths and keeping technical
/// details collapsed until requested.
pub fn error_banner(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    summary: &str,
    detail: Option<&str>,
    can_retry: bool,
) -> Option<ErrorBannerEvent> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut event = None;

    let frame = Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.error.gamma_multiply(0.65)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 10));

    ui.push_id(id, |ui| {
        frame.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Error")
                        .strong()
                        .color(palette.error)
                        .size(12.5),
                );
                ui.add(Label::new(RichText::new(summary).color(palette.text).size(13.0)).wrap());
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if can_retry
                    && ui
                        .add(
                            Button::new(RichText::new("Retry").color(palette.accent).size(12.0))
                                .frame(false),
                        )
                        .clicked()
                {
                    event = Some(ErrorBannerEvent::Retry);
                }
                if ui
                    .add(
                        Button::new(RichText::new("Dismiss").color(palette.muted).size(12.0))
                            .frame(false),
                    )
                    .clicked()
                {
                    event = Some(ErrorBannerEvent::Dismiss);
                }
            });
            if let Some(extra) = detail
                && !extra.trim().is_empty()
            {
                ui.add_space(4.0);
                CollapsingHeader::new(RichText::new("Details").size(12.0).color(palette.muted))
                    .id_salt(id.with("details"))
                    .show(ui, |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(extra)
                                    .monospace()
                                    .size(11.5)
                                    .color(palette.muted),
                            )
                            .wrap(),
                        );
                    });
            }
        });
    });

    event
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
    fn emits_retry_and_dismiss_and_hides_retry_and_blank_details_when_disabled() {
        let ctx = Context::default();
        let draw = |can_retry, detail, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 180.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = error_banner(
                        ui,
                        Id::unique("err_test"),
                        WorkbenchTheme::Light,
                        "Import could not finish.",
                        detail,
                        can_retry,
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
            let max_right = out
                .shapes
                .iter()
                .map(|s| s.clip_rect.right())
                .fold(0.0_f32, f32::max);
            (got, texts, max_right)
        };

        let (_, texts, max_right) = draw(true, Some("row 4: bad delimiter"), vec![]);
        assert!(texts.iter().any(|t| t == "Retry"));
        assert!(texts.iter().any(|t| t == "Dismiss"));
        assert!(texts.iter().any(|t| t == "Details"));
        assert!(max_right <= 280.1);

        let _ = draw(true, Some("row 4"), vec![key_press(Key::Tab)]);
        let (retry, _, _) = draw(true, Some("row 4"), vec![key_press(Key::Enter)]);
        assert_eq!(retry, Some(ErrorBannerEvent::Retry));

        let (_, no_retry_texts, _) = draw(false, Some("   "), vec![]);
        assert!(!no_retry_texts.iter().any(|t| t == "Retry"));
        assert!(!no_retry_texts.iter().any(|t| t == "Details"));
    }
}

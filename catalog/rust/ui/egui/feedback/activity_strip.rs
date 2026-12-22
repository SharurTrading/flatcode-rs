//! Compact background-activity strip for titlebars and status lines.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{Button, CornerRadius, Frame, Label, Margin, RichText, Spinner, Stroke, Ui};
use std::fmt::Write;

/// One in-flight background task summarized in [`activity_strip`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityItem<'a> {
    /// Stable task identifier returned when cancel is requested.
    pub id: u64,
    /// Concise task label.
    pub label: &'a str,
    /// Optional completion percentage (`0..=100`); `None` for indeterminate work.
    pub percent: Option<u8>,
    /// Whether cancellation is currently permitted.
    pub cancellable: bool,
}

/// Renders nothing when `tasks` is empty. When tasks are active, shows the
/// first task's truncated progress text, total concurrent count and a task-ID-scoped
/// cancel trigger. Returns the task ID when Cancel is activated.
pub fn activity_strip(
    ui: &mut Ui,
    theme: WorkbenchTheme,
    tasks: &[ActivityItem<'_>],
) -> Option<u64> {
    let first = tasks.first()?;
    let palette = WorkbenchPalette::for_theme(theme);
    let mut cancelled = None;

    let frame = Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3));

    ui.push_id(first.id, |ui| {
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add(Spinner::new().size(12.0).color(palette.accent));
                let mut text = String::from(first.label);
                if let Some(pct) = first.percent {
                    let _ = write!(text, " {}%", pct.min(100));
                }
                if tasks.len() > 1 {
                    let _ = write!(text, " (+{})", tasks.len().saturating_sub(1));
                }
                ui.add(Label::new(RichText::new(text).size(12.0).color(palette.text)).truncate());
                if first.cancellable
                    && ui
                        .add(
                            Button::new(RichText::new("Cancel").size(11.5).color(palette.muted))
                                .frame(false),
                        )
                        .clicked()
                {
                    cancelled = Some(first.id);
                }
            });
        });
    });

    cancelled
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
    fn hides_when_idle_clamps_percent_and_emits_task_id_on_cancel() {
        let ctx = Context::default();
        let mut idle_out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 48.0))),
                ..Default::default()
            },
            |ui| {
                assert_eq!(activity_strip(ui, WorkbenchTheme::Dark, &[]), None);
            },
        );
        idle_out.textures_delta.clear();
        assert_eq!(idle_out.shapes, []);

        let tasks = [
            ActivityItem {
                id: 77,
                label: "Indexing",
                percent: Some(140),
                cancellable: true,
            },
            ActivityItem {
                id: 88,
                label: "Syncing",
                percent: None,
                cancellable: false,
            },
        ];
        let draw = |events, list: &[ActivityItem<'_>]| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 48.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = activity_strip(ui, WorkbenchTheme::Dark, list);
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
            (got, texts)
        };
        let (res, texts) = draw(vec![], &tasks);
        assert_eq!(res, None);
        assert!(texts.iter().any(|t| t == "Indexing 100% (+1)"));
        let _ = draw(vec![key_press(Key::Tab)], &tasks);
        let (cancelled, _) = draw(vec![key_press(Key::Enter)], &tasks);
        assert_eq!(cancelled, Some(77));

        let (_, locked_texts) = draw(vec![], &tasks[1..]);
        assert!(!locked_texts.iter().any(|t| t == "Cancel"));
    }
}

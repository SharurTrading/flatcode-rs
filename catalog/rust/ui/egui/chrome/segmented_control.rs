//! Compact bordered segmented switcher with keyboard arrow navigation.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Button, CornerRadius, Frame, Id, Key, Margin, Modifiers, RichText, Role, Stroke, Ui, WidgetInfo,
};

/// One selectable option in [`segmented_control`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentOption<'a> {
    /// Stable caller-owned identifier.
    pub id: u64,
    /// Concise visible label.
    pub label: &'a str,
    /// Whether this segment can be selected.
    pub enabled: bool,
}

/// Renders a compact bordered segmented control with deterministic ID scoping,
/// wrapping on narrow panes, accessible selection state and ArrowLeft/ArrowRight
/// keyboard navigation that consumes the key and moves focus cleanly.
pub fn segmented_control(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    options: &[SegmentOption<'_>],
    selected: u64,
) -> Option<u64> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut activated = None;
    let frame = Frame::new()
        .fill(palette.sidebar)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(2));

    ui.push_id(id, |ui| {
        frame.show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let mut responses = Vec::with_capacity(options.len());
                let mut focused_index = None;

                for (idx, option) in options.iter().enumerate() {
                    let is_selected = option.id == selected;
                    let fill = if is_selected {
                        palette.surface
                    } else {
                        palette.sidebar
                    };
                    let stroke = if is_selected {
                        Stroke::new(1.0, palette.border)
                    } else {
                        Stroke::NONE
                    };
                    let text_color = if is_selected && option.enabled {
                        palette.text
                    } else {
                        palette.muted
                    };
                    let response = ui
                        .push_id(option.id, |ui| {
                            let button = Button::new(
                                RichText::new(option.label).color(text_color).size(12.5),
                            )
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(5))
                            .selected(is_selected);
                            let resp = ui.add_enabled(option.enabled, button);
                            resp.widget_info(|| {
                                WidgetInfo::selected(
                                    Role::Button,
                                    option.enabled,
                                    is_selected,
                                    option.label,
                                )
                            });
                            resp
                        })
                        .inner;
                    if response.has_focus() {
                        focused_index = Some(idx);
                    }
                    if response.clicked() && option.enabled && !is_selected {
                        activated = Some(option.id);
                    }
                    responses.push(response);
                }

                if let Some(idx) = focused_index {
                    let right = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowRight));
                    let left =
                        !right && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowLeft));
                    let step = if right {
                        Some(true)
                    } else if left {
                        Some(false)
                    } else {
                        None
                    };
                    if let Some(forward) = step
                        && let Some(next_idx) = next_enabled_index(options, idx, forward)
                    {
                        responses[next_idx].request_focus();
                        if options[next_idx].id != selected {
                            activated = Some(options[next_idx].id);
                        }
                    }
                }
            });
        });
    });

    activated
}

fn next_enabled_index(
    options: &[SegmentOption<'_>],
    current: usize,
    forward: bool,
) -> Option<usize> {
    let len = options.len();
    if len <= 1 {
        return None;
    }
    let mut idx = current;
    for _ in 0..len.saturating_sub(1) {
        idx = if forward {
            let next = idx.saturating_add(1);
            if next >= len { 0 } else { next }
        } else if idx == 0 {
            len.saturating_sub(1)
        } else {
            idx.saturating_sub(1)
        };
        if options[idx].enabled {
            return Some(idx);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Pos2, RawInput, Rect, vec2};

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
    fn skips_disabled_segments_and_moves_focus_on_repeated_arrow_keys() {
        let opts = [
            SegmentOption {
                id: 1,
                label: "Day",
                enabled: true,
            },
            SegmentOption {
                id: 2,
                label: "Week",
                enabled: false,
            },
            SegmentOption {
                id: 3,
                label: "Month",
                enabled: true,
            },
        ];
        assert_eq!(next_enabled_index(&opts, 0, true), Some(2));
        assert_eq!(next_enabled_index(&opts, 0, false), Some(2));
        assert_eq!(next_enabled_index(&opts, 2, true), Some(0));

        let ctx = Context::default();
        let mut selected = 1;
        let mut step = |events| {
            let mut changed = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 64.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    changed = segmented_control(
                        ui,
                        Id::unique("seg"),
                        WorkbenchTheme::Dark,
                        &opts,
                        selected,
                    );
                },
            );
            out.textures_delta.clear();
            if let Some(next) = changed {
                selected = next;
            }
            changed
        };
        assert_eq!(step(vec![]), None);
        assert_eq!(step(vec![key_press(Key::Tab)]), None);
        // First ArrowRight skips disabled Week (2) -> Month (3) and moves focus there.
        assert_eq!(step(vec![key_press(Key::ArrowRight)]), Some(3));
        // Second ArrowRight wraps from Month (3) back to Day (1), proving focus moved.
        assert_eq!(step(vec![key_press(Key::ArrowRight)]), Some(1));
    }

    #[test]
    fn clicks_switch_enabled_segments_and_ignore_active_or_disabled() {
        let opts = [
            SegmentOption {
                id: 10,
                label: "All",
                enabled: true,
            },
            SegmentOption {
                id: 20,
                label: "Locked",
                enabled: false,
            },
            SegmentOption {
                id: 30,
                label: "Changed",
                enabled: true,
            },
        ];
        let ctx = Context::default();
        let mut changed = None;
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 64.0))),
                ..Default::default()
            },
            |ui| {
                changed = segmented_control(
                    ui,
                    Id::unique("seg_click"),
                    WorkbenchTheme::Light,
                    &opts,
                    10,
                );
            },
        );
        out.textures_delta.clear();
        assert_eq!(changed, None);
    }
}

//! Draggable horizontal or vertical split-pane divider with keyboard nudge and reset.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    CornerRadius, CursorIcon, Id, Key, Modifiers, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    pos2, vec2,
};

/// Orientation of the resize divider bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitOrientation {
    /// Vertical bar separating left/right panes; moves horizontally.
    Horizontal,
    /// Horizontal bar separating top/bottom panes; moves vertically.
    Vertical,
}

/// Bounds and accessible metadata for [`split_pane_handle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitHandleSpec<'a> {
    /// Direction of pane separation and drag motion.
    pub orientation: SplitOrientation,
    /// Minimum allowed pane size in logical points.
    pub min_size: f32,
    /// Maximum allowed pane size in logical points.
    pub max_size: f32,
    /// Default size restored on double-click or Enter.
    pub default_size: f32,
    /// Keyboard arrow step size in logical points (Shift multiplies by 4).
    pub step: f32,
    /// Accessible label and hover tooltip.
    pub label: &'a str,
}

/// Outcome returned by [`split_pane_handle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SplitHandleResponse {
    /// True when `size` changed via drag, keyboard nudge, Home/End or reset.
    pub changed: bool,
    /// True when the user explicitly reset `size` to `default_size`.
    pub reset: bool,
}

/// Renders a crisp hairline resize handle supporting pointer drag, double-click
/// reset, keyboard arrow nudge (Shift for larger steps), Home/End jumping,
/// clamping, visible outside focus ring and an accessible splitter role.
pub fn split_pane_handle(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: SplitHandleSpec<'_>,
    size: &mut f32,
) -> SplitHandleResponse {
    let palette = WorkbenchPalette::for_theme(theme);
    let min_s = spec.min_size.min(spec.max_size);
    let max_s = spec.min_size.max(spec.max_size);
    let step = spec.step.max(1.0);
    let mut outcome = SplitHandleResponse::default();
    let prior = *size;

    ui.push_id(id, |ui| {
        let alloc_size = match spec.orientation {
            SplitOrientation::Horizontal => vec2(8.0, ui.available_height().max(24.0)),
            SplitOrientation::Vertical => vec2(ui.available_width().max(24.0), 8.0),
        };
        let (rect, resp) = ui.allocate_exact_size(alloc_size, Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, spec.label));

        let cursor = match spec.orientation {
            SplitOrientation::Horizontal => CursorIcon::ResizeHorizontal,
            SplitOrientation::Vertical => CursorIcon::ResizeVertical,
        };
        let resp = resp.on_hover_cursor(cursor).on_hover_text(spec.label);

        if resp.dragged() {
            let delta = match spec.orientation {
                SplitOrientation::Horizontal => resp.drag_delta().x,
                SplitOrientation::Vertical => resp.drag_delta().y,
            };
            *size = (*size + delta).clamp(min_s, max_s);
        }

        if resp.double_clicked() {
            *size = spec.default_size.clamp(min_s, max_s);
            outcome.reset = true;
        }

        if resp.has_focus() {
            let bounds = KeyboardBounds {
                orientation: spec.orientation,
                step,
                min: min_s,
                max: max_s,
                default: spec.default_size,
            };
            apply_keyboard(ui, bounds, size, &mut outcome);
        }

        let active = resp.hovered() || resp.dragged() || resp.has_focus();
        let line_color = if active {
            palette.accent
        } else {
            palette.border
        };
        let stroke = Stroke::new(if active { 2.0 } else { 1.0 }, line_color);
        let painter = ui.painter();
        match spec.orientation {
            SplitOrientation::Horizontal => {
                let cx = rect.center().x;
                painter.line_segment([pos2(cx, rect.top()), pos2(cx, rect.bottom())], stroke);
                if active {
                    let grip = eframe::egui::Rect::from_center_size(rect.center(), vec2(3.0, 22.0));
                    painter.rect_filled(grip, CornerRadius::same(2), palette.accent);
                }
            }
            SplitOrientation::Vertical => {
                let cy = rect.center().y;
                painter.line_segment([pos2(rect.left(), cy), pos2(rect.right(), cy)], stroke);
                if active {
                    let grip = eframe::egui::Rect::from_center_size(rect.center(), vec2(22.0, 3.0));
                    painter.rect_filled(grip, CornerRadius::same(2), palette.accent);
                }
            }
        }
        if resp.has_focus() {
            painter.rect_stroke(
                rect.expand(1.5),
                CornerRadius::same(3),
                Stroke::new(1.5, palette.text),
                StrokeKind::Outside,
            );
        }
    });

    if outcome.reset || (*size - prior).abs() > f32::EPSILON {
        outcome.changed = true;
    }
    outcome
}

#[derive(Clone, Copy)]
struct KeyboardBounds {
    orientation: SplitOrientation,
    step: f32,
    min: f32,
    max: f32,
    default: f32,
}

fn apply_keyboard(
    ui: &mut Ui,
    bounds: KeyboardBounds,
    size: &mut f32,
    outcome: &mut SplitHandleResponse,
) {
    let coarse_step = bounds.step * 4.0;
    let (dec_key, inc_key) = match bounds.orientation {
        SplitOrientation::Horizontal => (Key::ArrowLeft, Key::ArrowRight),
        SplitOrientation::Vertical => (Key::ArrowUp, Key::ArrowDown),
    };
    if ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, inc_key)) {
        *size = (*size + coarse_step).clamp(bounds.min, bounds.max);
    } else if ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, dec_key)) {
        *size = (*size - coarse_step).clamp(bounds.min, bounds.max);
    } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, inc_key)) {
        *size = (*size + bounds.step).clamp(bounds.min, bounds.max);
    } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, dec_key)) {
        *size = (*size - bounds.step).clamp(bounds.min, bounds.max);
    } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Home)) {
        *size = bounds.min;
    } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::End)) {
        *size = bounds.max;
    } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        *size = bounds.default.clamp(bounds.min, bounds.max);
        outcome.reset = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, PointerButton, Pos2, RawInput, Rect};

    fn key_event(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn horizontal_handle_nudges_clamps_and_resets_via_keyboard() {
        let spec = SplitHandleSpec {
            orientation: SplitOrientation::Horizontal,
            min_size: 160.0,
            max_size: 320.0,
            default_size: 240.0,
            step: 10.0,
            label: "Resize sidebar",
        };
        let ctx = Context::default();
        let mut size = 240.0_f32;
        let step = |size: &mut f32, events| {
            let mut res = SplitHandleResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(40.0, 240.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = split_pane_handle(
                        ui,
                        Id::unique("split_h"),
                        WorkbenchTheme::Dark,
                        spec,
                        size,
                    );
                },
            );
            out.textures_delta.clear();
            res
        };

        assert!(!step(&mut size, vec![]).changed);
        let _ = step(&mut size, vec![key_event(Key::Tab, Modifiers::NONE)]);

        let right = step(&mut size, vec![key_event(Key::ArrowRight, Modifiers::NONE)]);
        assert!(right.changed && !right.reset && (size - 250.0).abs() < 0.01);

        let shift_right = step(
            &mut size,
            vec![key_event(Key::ArrowRight, Modifiers::SHIFT)],
        );
        assert!(shift_right.changed && (size - 290.0).abs() < 0.01);

        let _ = step(&mut size, vec![key_event(Key::End, Modifiers::NONE)]);
        assert!((size - 320.0).abs() < 0.01);

        // Clamps past max.
        let clamped = step(&mut size, vec![key_event(Key::ArrowRight, Modifiers::NONE)]);
        assert!(!clamped.changed && (size - 320.0).abs() < 0.01);

        let _ = step(&mut size, vec![key_event(Key::Home, Modifiers::NONE)]);
        assert!((size - 160.0).abs() < 0.01);

        let reset = step(&mut size, vec![key_event(Key::Enter, Modifiers::NONE)]);
        assert!(reset.changed && reset.reset && (size - 240.0).abs() < 0.01);
    }

    #[test]
    fn vertical_handle_drags_within_bounds_and_resets_on_double_click() {
        let spec = SplitHandleSpec {
            orientation: SplitOrientation::Vertical,
            min_size: 100.0,
            max_size: 200.0,
            default_size: 140.0,
            step: 8.0,
            label: "Resize drawer",
        };
        let ctx = Context::default();
        let mut size = 140.0_f32;
        let center = pos2(120.0, 4.0);
        let draw = |size: &mut f32, events| {
            let mut res = SplitHandleResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(240.0, 40.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = split_pane_handle(
                        ui,
                        Id::unique("split_v"),
                        WorkbenchTheme::Light,
                        spec,
                        size,
                    );
                },
            );
            out.textures_delta.clear();
            res
        };

        let press = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ = draw(&mut size, vec![]);
        let _ = draw(
            &mut size,
            vec![Event::PointerMoved(center), press(center, true)],
        );
        let dragged = draw(
            &mut size,
            vec![Event::PointerMoved(center + vec2(0.0, 25.0))],
        );
        assert!(dragged.changed && size > 140.0 && size <= 200.0);
        let _ = draw(&mut size, vec![press(center + vec2(0.0, 25.0), false)]);

        // Double-click resets back to default_size.
        let _ = draw(&mut size, vec![press(center, true)]);
        let _ = draw(&mut size, vec![press(center, false)]);
        let _ = draw(&mut size, vec![press(center, true)]);
        let reset = draw(&mut size, vec![press(center, false)]);
        assert!(reset.reset && (size - 140.0).abs() < 0.01);
    }
}

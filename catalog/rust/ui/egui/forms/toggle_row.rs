//! Clean desktop settings toggle row with modified indicator and reset action.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Align, Button, CornerRadius, Id, Label, Layout, RichText, Role, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

/// Configuration for one boolean settings row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleRowSpec<'a> {
    /// Short setting title.
    pub title: &'a str,
    /// Optional concise muted explanation.
    pub description: Option<&'a str>,
    /// Default value used to highlight modified state and enable reset.
    pub default_value: bool,
    /// Whether the toggle can be changed.
    pub enabled: bool,
}

/// Interaction result emitted by [`toggle_row`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleRowResponse {
    /// True when the boolean value changed via click, keyboard or reset.
    pub changed: bool,
    /// True when the user explicitly clicked Reset.
    pub reset: bool,
}

/// Renders a refined toggle row with deterministic ID scoping, aligned switch,
/// accessible state, outside focus ring, modified-from-default dot and reset trigger.
pub fn toggle_row(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: ToggleRowSpec<'_>,
    value: &mut bool,
) -> ToggleRowResponse {
    let palette = WorkbenchPalette::for_theme(theme);
    let modified = *value != spec.default_value;
    let mut response = ToggleRowResponse::default();

    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            let reserved = if modified && spec.enabled {
                104.0
            } else {
                48.0
            };
            let text_w = (ui.available_width() - reserved).max(0.0);
            let mut title_id = None;
            ui.vertical(|ui| {
                ui.set_max_width(text_w);
                ui.horizontal_wrapped(|ui| {
                    let title_color = if spec.enabled {
                        palette.text
                    } else {
                        palette.muted
                    };
                    let title_resp = ui.add(
                        Label::new(RichText::new(spec.title).size(13.5).color(title_color)).wrap(),
                    );
                    title_id = Some(title_resp.id);
                    if modified {
                        let (dot, _) = ui.allocate_exact_size(vec2(6.0, 6.0), Sense::hover());
                        ui.painter()
                            .circle_filled(dot.center(), 3.0, palette.accent);
                    }
                });
                if let Some(desc) = spec.description {
                    ui.add(Label::new(RichText::new(desc).size(12.0).color(palette.muted)).wrap());
                }
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let switch_resp = draw_switch(ui, palette, *value, spec.enabled, spec.title);
                if let Some(tid) = title_id {
                    switch_resp.clone().labelled_by(tid);
                }
                if switch_resp.clicked() && spec.enabled {
                    *value = !*value;
                    response.changed = true;
                }
                if modified
                    && spec.enabled
                    && ui
                        .add(
                            Button::new(RichText::new("Reset").size(11.5).color(palette.muted))
                                .frame(false),
                        )
                        .clicked()
                {
                    *value = spec.default_value;
                    response.changed = true;
                    response.reset = true;
                }
            });
        });
    });

    response
}

fn draw_switch(
    ui: &mut Ui,
    palette: WorkbenchPalette,
    on: bool,
    enabled: bool,
    title: &str,
) -> eframe::egui::Response {
    let size = vec2(34.0, 20.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, title));
    let track_fill = if !enabled {
        palette.surface
    } else if on {
        palette.accent
    } else {
        palette.hover
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        track_fill,
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(12),
            Stroke::new(1.5, palette.text),
            StrokeKind::Outside,
        );
    }
    let knob_x = if on {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    let knob_color = if !enabled {
        palette.muted
    } else if on {
        palette.canvas
    } else {
        palette.text
    };
    ui.painter()
        .circle_filled(pos2(knob_x, rect.center().y), 7.0, knob_color);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect};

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
    fn toggles_via_keyboard_and_resets_to_default_when_enabled() {
        let spec = ToggleRowSpec {
            title: "Compact rows",
            description: Some("Reduce table row padding."),
            default_value: false,
            enabled: true,
        };
        let ctx = Context::default();
        let mut val = false;
        let step = |val: &mut bool, events, enabled| {
            let mut res = ToggleRowResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 120.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = toggle_row(
                        ui,
                        Id::unique("toggle_test"),
                        WorkbenchTheme::Dark,
                        ToggleRowSpec { enabled, ..spec },
                        val,
                    );
                },
            );
            out.textures_delta.clear();
            res
        };

        assert!(!step(&mut val, vec![], true).changed);
        // Tab focuses the switch, Space toggles it ON.
        let _ = step(&mut val, vec![key_press(Key::Tab)], true);
        let toggled = step(&mut val, vec![key_press(Key::Space)], true);
        assert!(toggled.changed && !toggled.reset && val);

        // Next Tab moves focus to Reset (which appears when modified); Enter resets to false.
        let _ = step(&mut val, vec![key_press(Key::Tab)], true);
        let reset = step(&mut val, vec![key_press(Key::Enter)], true);
        assert!(reset.changed && reset.reset && !val);

        // Disabled switch ignores keyboard activation.
        let disabled = step(&mut val, vec![key_press(Key::Space)], false);
        assert!(!disabled.changed && !val);
    }
}

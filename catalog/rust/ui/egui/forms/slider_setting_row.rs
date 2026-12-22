//! Settings slider row with modified indicator, formatted readout and reset action.

use crate::{
    theme_tokens::{ThemeTokens, UiDensity},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
};
use eframe::egui::{Align, Button, Id, Label, Layout, RichText, Sense, Slider, Ui, vec2};

/// Configuration for one numeric settings slider row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRowSpec<'a> {
    /// Short setting title.
    pub title: &'a str,
    /// Optional concise muted explanation.
    pub description: Option<&'a str>,
    /// Minimum allowed value.
    pub min: f32,
    /// Maximum allowed value.
    pub max: f32,
    /// Step increment for slider movement.
    pub step: f32,
    /// Default value used for modified indicator and Reset.
    pub default_value: f32,
    /// Optional suffix unit displayed after the formatted value (e.g. `"px"` or `"%"`).
    pub unit: &'a str,
    /// Density preset controlling row height and spacing tokens.
    pub density: UiDensity,
    /// Whether the slider and reset controls are interactive.
    pub enabled: bool,
}

/// Interaction result emitted by [`slider_setting_row`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliderRowResponse {
    /// True when the value changed via slider or Reset.
    pub changed: bool,
    /// True when the user clicked Reset.
    pub reset: bool,
}

fn format_readout(value: f32, step: f32, unit: &str) -> String {
    let number = if (step - step.round()).abs() < 1e-4 {
        format!("{value:.0}")
    } else if (step * 10.0 - (step * 10.0).round()).abs() < 1e-3 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    if unit.is_empty() {
        number
    } else {
        format!("{number}{unit}")
    }
}

/// Renders a refined settings slider row matching `toggle_row`: title, optional
/// wrapped description, modified dot, Reset trigger, formatted value readout,
/// density-aware height and deterministic ID scoping.
pub fn slider_setting_row(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: SliderRowSpec<'_>,
    value: &mut f32,
) -> SliderRowResponse {
    let palette = WorkbenchPalette::for_theme(theme);
    let tokens = ThemeTokens::for_density(spec.density);
    let min_v = spec.min.min(spec.max);
    let max_v = spec.min.max(spec.max);
    let step = spec.step.max(0.01);
    let tolerance = (step * 0.25).max(0.001);
    let modified = (*value - spec.default_value).abs() > tolerance;
    let mut response = SliderRowResponse::default();
    let stacked = ui.available_width() < 460.0;

    ui.push_id(id, |ui| {
        ui.set_min_height(tokens.row_height);
        let ctx = ControlRenderCtx {
            palette,
            tokens,
            spec,
            min_v,
            max_v,
            step,
            modified,
        };
        if stacked {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = tokens.gap_y;
                let title_id = render_label_block(ui, palette, spec, modified);
                render_controls(ui, &ctx, title_id, value, &mut response);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = tokens.gap_x;
                let reserved = if modified && spec.enabled {
                    260.0
                } else {
                    210.0
                };
                let text_w = (ui.available_width() - reserved).max(80.0);
                let mut title_id = None;
                ui.vertical(|ui| {
                    ui.set_max_width(text_w);
                    title_id = render_label_block(ui, palette, spec, modified);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    render_controls(ui, &ctx, title_id, value, &mut response);
                });
            });
        }
    });

    response
}

fn render_label_block(
    ui: &mut Ui,
    palette: WorkbenchPalette,
    spec: SliderRowSpec<'_>,
    modified: bool,
) -> Option<Id> {
    let mut title_id = None;
    ui.horizontal_wrapped(|ui| {
        let title_color = if spec.enabled {
            palette.text
        } else {
            palette.muted
        };
        let title_resp =
            ui.add(Label::new(RichText::new(spec.title).size(13.5).color(title_color)).wrap());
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
    title_id
}

struct ControlRenderCtx<'a> {
    palette: WorkbenchPalette,
    tokens: ThemeTokens,
    spec: SliderRowSpec<'a>,
    min_v: f32,
    max_v: f32,
    step: f32,
    modified: bool,
}

fn render_controls(
    ui: &mut Ui,
    ctx: &ControlRenderCtx<'_>,
    title_id: Option<Id>,
    value: &mut f32,
    response: &mut SliderRowResponse,
) {
    let readout_color = if ctx.spec.enabled {
        ctx.palette.text
    } else {
        ctx.palette.muted
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ctx.tokens.gap_x;
        ui.set_min_height(ctx.tokens.control_height);
        if ctx.modified
            && ctx.spec.enabled
            && ui
                .add(
                    Button::new(RichText::new("Reset").size(11.5).color(ctx.palette.muted))
                        .frame(false),
                )
                .clicked()
        {
            *value = ctx.spec.default_value.clamp(ctx.min_v, ctx.max_v);
            response.changed = true;
            response.reset = true;
        }
        let slider = Slider::new(value, ctx.min_v..=ctx.max_v)
            .show_value(false)
            .step_by(f64::from(ctx.step));
        let resp = ui
            .add_enabled(ctx.spec.enabled, slider)
            .on_hover_text(ctx.spec.title);
        if let Some(tid) = title_id {
            let _ = resp.clone().labelled_by(tid);
        }
        if resp.changed() && ctx.spec.enabled {
            response.changed = true;
        }
        let readout = format_readout(*value, ctx.step, ctx.spec.unit);
        ui.label(
            RichText::new(readout)
                .monospace()
                .size(12.0)
                .color(readout_color),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape};

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn texts(shapes: &[eframe::egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn readout_formats_precision_and_unit() {
        assert_eq!(format_readout(14.0, 1.0, " px"), "14 px");
        assert_eq!(format_readout(1.25, 0.25, ""), "1.25");
        assert_eq!(format_readout(0.8, 0.1, "s"), "0.8s");
    }

    #[test]
    fn shows_reset_when_modified_and_ignores_input_when_disabled() {
        let base = SliderRowSpec {
            title: "Font size",
            description: Some("Base editor size."),
            min: 10.0,
            max: 24.0,
            step: 1.0,
            default_value: 14.0,
            unit: " px",
            density: UiDensity::Compact,
            enabled: true,
        };
        let ctx = Context::default();
        let mut val = 14.0_f32;
        let step = |val: &mut f32, width, enabled, theme, events| {
            let mut res = SliderRowResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 120.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = slider_setting_row(
                        ui,
                        Id::unique("slider_row"),
                        theme,
                        SliderRowSpec { enabled, ..base },
                        val,
                    );
                },
            );
            out.textures_delta.clear();
            (res, texts(&out.shapes))
        };

        let (_, initial_texts) = step(&mut val, 600.0, true, WorkbenchTheme::Dark, vec![]);
        assert!(initial_texts.iter().any(|t| t == "14 px"));
        assert!(!initial_texts.iter().any(|t| t == "Reset"));

        val = 18.0;
        let (_, mod_texts) = step(&mut val, 600.0, true, WorkbenchTheme::Light, vec![]);
        assert!(mod_texts.iter().any(|t| t == "18 px"));
        assert!(mod_texts.iter().any(|t| t == "Reset"));

        // Narrow width still renders title, readout and Reset cleanly.
        let _ = step(&mut val, 320.0, true, WorkbenchTheme::Light, vec![]);
        let _ = step(
            &mut val,
            320.0,
            true,
            WorkbenchTheme::Light,
            vec![key_press(Key::Tab)],
        );
        let (reset, after_texts) = step(
            &mut val,
            320.0,
            true,
            WorkbenchTheme::Light,
            vec![key_press(Key::Enter)],
        );
        assert!(reset.changed && reset.reset && (val - 14.0).abs() < 0.01);
        assert!(after_texts.iter().any(|t| t == "14 px"));

        val = 16.0;
        let (disabled, _) = step(
            &mut val,
            600.0,
            false,
            WorkbenchTheme::Dark,
            vec![key_press(Key::ArrowRight)],
        );
        assert!(!disabled.changed && (val - 16.0).abs() < 0.01);
    }
}

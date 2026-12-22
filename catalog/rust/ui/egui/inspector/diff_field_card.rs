//! Side-by-side or stacked field conflict card with explicit Keep Local/Remote choice.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Button, CornerRadius, Frame, Id, Label, Margin, Rect, RichText, Role, Stroke, Ui, WidgetInfo,
    vec2,
};

/// Resolution chosen for a conflicting field value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffChoice {
    /// Retain the local value.
    Local,
    /// Accept the incoming remote value.
    Remote,
}

/// Borrowed data describing one field conflict in [`diff_field_card`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffFieldSpec<'a> {
    /// Field identifier or display label.
    pub field_name: &'a str,
    /// Optional common ancestor value.
    pub base: Option<&'a str>,
    /// Local working value.
    pub local: &'a str,
    /// Remote incoming value.
    pub remote: &'a str,
    /// Current host-owned resolution, if any.
    pub selected: Option<DiffChoice>,
    /// Whether resolution buttons are enabled.
    pub enabled: bool,
}

/// Renders a responsive field conflict card (side-by-side on wide panes, stacked
/// on narrow panes) showing optional Base, Local and Remote values with explicit
/// Keep Local / Keep Remote buttons.
pub fn diff_field_card(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: DiffFieldSpec<'_>,
) -> Option<DiffChoice> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut picked = None;
    let wide = ui.available_width() >= 480.0;

    ui.push_id(id, |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                render_header(ui, palette, &spec);
                if let Some(base_val) = spec.base {
                    ui.add_space(6.0);
                    render_base_row(ui, palette, base_val);
                }
                ui.add_space(8.0);
                if wide {
                    let gap = 8.0_f32;
                    let col_w = ((ui.available_width() - gap) * 0.5).max(120.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        let (l_pick, _) = render_side(
                            ui,
                            palette,
                            col_w,
                            &SideSpec {
                                tag: "LOCAL",
                                action_label: "Keep Local",
                                value: spec.local,
                                is_selected: spec.selected == Some(DiffChoice::Local),
                                enabled: spec.enabled,
                            },
                        );
                        let (r_pick, _) = render_side(
                            ui,
                            palette,
                            col_w,
                            &SideSpec {
                                tag: "REMOTE",
                                action_label: "Keep Remote",
                                value: spec.remote,
                                is_selected: spec.selected == Some(DiffChoice::Remote),
                                enabled: spec.enabled,
                            },
                        );
                        if l_pick {
                            picked = Some(DiffChoice::Local);
                        } else if r_pick {
                            picked = Some(DiffChoice::Remote);
                        }
                    });
                } else {
                    let col_w = ui.available_width().max(80.0);
                    let (l_pick, _) = render_side(
                        ui,
                        palette,
                        col_w,
                        &SideSpec {
                            tag: "LOCAL",
                            action_label: "Keep Local",
                            value: spec.local,
                            is_selected: spec.selected == Some(DiffChoice::Local),
                            enabled: spec.enabled,
                        },
                    );
                    ui.add_space(8.0);
                    let (r_pick, _) = render_side(
                        ui,
                        palette,
                        col_w,
                        &SideSpec {
                            tag: "REMOTE",
                            action_label: "Keep Remote",
                            value: spec.remote,
                            is_selected: spec.selected == Some(DiffChoice::Remote),
                            enabled: spec.enabled,
                        },
                    );
                    if l_pick {
                        picked = Some(DiffChoice::Local);
                    } else if r_pick {
                        picked = Some(DiffChoice::Remote);
                    }
                }
            });
    });

    picked
}

fn render_header(ui: &mut Ui, palette: WorkbenchPalette, spec: &DiffFieldSpec<'_>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(spec.field_name)
                .strong()
                .size(13.5)
                .color(palette.text),
        );
        let (badge_text, badge_color) = match spec.selected {
            Some(DiffChoice::Local) => ("Resolved: Local", palette.success),
            Some(DiffChoice::Remote) => ("Resolved: Remote", palette.success),
            None => ("Conflict", palette.warning),
        };
        Frame::new()
            .fill(palette.sidebar)
            .stroke(Stroke::new(1.0, badge_color.gamma_multiply(0.55)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(7, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(badge_text).size(11.0).color(badge_color));
            });
    });
}

fn render_base_row(ui: &mut Ui, palette: WorkbenchPalette, value: &str) {
    Frame::new()
        .fill(palette.sidebar)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("BASE")
                        .size(10.5)
                        .strong()
                        .color(palette.muted),
                );
                ui.add(
                    Label::new(
                        RichText::new(value)
                            .monospace()
                            .size(12.0)
                            .color(palette.muted),
                    )
                    .wrap(),
                );
            });
        });
}

struct SideSpec<'a> {
    tag: &'a str,
    action_label: &'a str,
    value: &'a str,
    is_selected: bool,
    enabled: bool,
}

fn render_side(
    ui: &mut Ui,
    palette: WorkbenchPalette,
    width: f32,
    side: &SideSpec<'_>,
) -> (bool, Rect) {
    let border = if side.is_selected {
        Stroke::new(1.5, palette.accent)
    } else {
        Stroke::new(1.0, palette.border)
    };
    let fill = if side.is_selected {
        palette.selected
    } else {
        palette.canvas
    };
    let mut clicked = false;
    let frame_resp = Frame::new()
        .fill(fill)
        .stroke(border)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width((width - 18.0).max(60.0));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(side.tag)
                        .size(10.5)
                        .strong()
                        .color(palette.muted),
                );
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new(side.value)
                            .monospace()
                            .size(12.0)
                            .color(palette.text),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                let btn_color = if side.enabled {
                    palette.text
                } else {
                    palette.muted
                };
                let btn = ui.add_enabled(
                    side.enabled,
                    Button::new(RichText::new(side.action_label).size(12.0).color(btn_color))
                        .selected(side.is_selected)
                        .min_size(vec2(0.0, 26.0)),
                );
                btn.widget_info(|| {
                    WidgetInfo::selected(
                        Role::Button,
                        side.enabled,
                        side.is_selected,
                        side.action_label,
                    )
                });
                clicked = btn.clicked() && side.enabled;
            });
        });
    (clicked, frame_resp.response.rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Shape};

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn collect_texts(shapes: &[eframe::egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    fn run_card(
        ctx: &Context,
        width: f32,
        base: Option<&str>,
        selected: Option<DiffChoice>,
        enabled: bool,
        theme: WorkbenchTheme,
        events: Vec<Event>,
    ) -> (Option<DiffChoice>, Vec<eframe::egui::epaint::ClippedShape>) {
        let mut got = None;
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 280.0))),
                events,
                ..Default::default()
            },
            |ui| {
                got = diff_field_card(
                    ui,
                    Id::unique("diff_card"),
                    theme,
                    DiffFieldSpec {
                        field_name: "endpoint_url",
                        base,
                        local: "https://local.example",
                        remote: "https://remote.example",
                        selected,
                        enabled,
                    },
                );
            },
        );
        out.textures_delta.clear();
        (got, out.shapes)
    }

    #[test]
    fn switches_between_side_by_side_and_stacked_layout() {
        let ctx = Context::default();
        let (_, wide_shapes) = run_card(
            &ctx,
            680.0,
            Some("https://base.example"),
            None,
            true,
            WorkbenchTheme::Dark,
            vec![],
        );
        let wide_texts = collect_texts(&wide_shapes);
        assert!(wide_texts.iter().any(|t| t == "BASE"));
        assert!(wide_texts.iter().any(|t| t == "Conflict"));

        let label_pos = |shapes: &[eframe::egui::epaint::ClippedShape], target: &str| {
            shapes.iter().find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == target => Some(t.pos),
                _ => None,
            })
        };
        let lp_wide = label_pos(&wide_shapes, "LOCAL");
        let rp_wide = label_pos(&wide_shapes, "REMOTE");
        assert!(
            matches!((lp_wide, rp_wide), (Some(lp), Some(rp)) if (lp.y - rp.y).abs() < 2.0 && rp.x > lp.x)
        );

        let (_, narrow_shapes) = run_card(
            &ctx,
            320.0,
            None,
            Some(DiffChoice::Local),
            true,
            WorkbenchTheme::Light,
            vec![],
        );
        let narrow_texts = collect_texts(&narrow_shapes);
        assert!(!narrow_texts.iter().any(|t| t == "BASE"));
        assert!(narrow_texts.iter().any(|t| t == "Resolved: Local"));
        let lp_narrow = label_pos(&narrow_shapes, "LOCAL");
        let rp_narrow = label_pos(&narrow_shapes, "REMOTE");
        assert!(matches!((lp_narrow, rp_narrow), (Some(lp), Some(rp)) if rp.y > lp.y));
    }

    #[test]
    fn keyboard_selects_local_or_remote_and_disabled_ignores_input() {
        let ctx = Context::default();
        let _ = run_card(
            &ctx,
            680.0,
            None,
            None,
            true,
            WorkbenchTheme::Dark,
            vec![key_press(Key::Tab)],
        );
        assert_eq!(
            run_card(
                &ctx,
                680.0,
                None,
                None,
                true,
                WorkbenchTheme::Dark,
                vec![key_press(Key::Enter)],
            )
            .0,
            Some(DiffChoice::Local)
        );
        let _ = run_card(
            &ctx,
            680.0,
            None,
            None,
            true,
            WorkbenchTheme::Dark,
            vec![key_press(Key::Tab)],
        );
        assert_eq!(
            run_card(
                &ctx,
                680.0,
                None,
                None,
                true,
                WorkbenchTheme::Dark,
                vec![key_press(Key::Space)],
            )
            .0,
            Some(DiffChoice::Remote)
        );
        assert_eq!(
            run_card(
                &ctx,
                680.0,
                None,
                None,
                false,
                WorkbenchTheme::Dark,
                vec![key_press(Key::Enter)],
            )
            .0,
            None
        );
    }
}

//! Bordered hairline strip of icon actions with tooltips and accessible state.

use crate::{
    workbench_icon::{WorkbenchIcon, paint_workbench_icon},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
};
use eframe::egui::{
    CornerRadius, Frame, Id, Margin, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2,
    vec2,
};

/// One action rendered inside [`icon_action_group`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconAction<'a> {
    /// Stable unique identifier returned on activation.
    pub id: u64,
    /// Line icon rendered inside the button.
    pub icon: WorkbenchIcon,
    /// Tooltip and accessible label for screen readers.
    pub label: &'a str,
    /// Highlights this item as active/selected.
    pub selected: bool,
    /// Whether the action accepts pointer or keyboard activation.
    pub enabled: bool,
}

/// Renders a compact bordered hairline strip of icon buttons with deterministic
/// ID scoping, selected highlight, disabled semantics, tooltips and accessible labels.
pub fn icon_action_group(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    actions: &[IconAction<'_>],
) -> Option<u64> {
    if actions.is_empty() {
        return None;
    }
    let palette = WorkbenchPalette::for_theme(theme);
    let mut activated = None;
    let frame = Frame::new()
        .fill(palette.sidebar)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(2));

    ui.push_id(id, |ui| {
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (idx, action) in actions.iter().enumerate() {
                    if idx > 0 {
                        let (div_rect, _) = ui.allocate_exact_size(vec2(1.0, 18.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                pos2(div_rect.center().x, div_rect.top()),
                                pos2(div_rect.center().x, div_rect.bottom()),
                            ],
                            Stroke::new(1.0, palette.border),
                        );
                    }
                    let clicked = ui
                        .push_id(action.id, |ui| render_action_button(ui, palette, *action))
                        .inner;
                    if clicked && action.enabled {
                        activated = Some(action.id);
                    }
                }
            });
        });
    });

    activated
}

fn render_action_button(ui: &mut Ui, palette: WorkbenchPalette, action: IconAction<'_>) -> bool {
    let sense = if action.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 26.0), sense);
    resp.widget_info(|| {
        WidgetInfo::selected(Role::Button, action.enabled, action.selected, action.label)
    });

    let fill = if action.selected && action.enabled {
        palette.selected
    } else if resp.hovered() && action.enabled {
        palette.hover
    } else {
        palette.sidebar
    };
    let border = if action.selected && action.enabled {
        Stroke::new(1.0, palette.accent)
    } else {
        Stroke::NONE
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(4),
        fill,
        border,
        StrokeKind::Inside,
    );

    if resp.has_focus() && action.enabled {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(5),
            Stroke::new(1.5, palette.accent),
            StrokeKind::Outside,
        );
    }

    let icon_color = if !action.enabled {
        palette.muted
    } else if action.selected || resp.has_focus() {
        palette.accent
    } else {
        palette.text
    };
    paint_workbench_icon(
        ui,
        Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
        action.icon,
        icon_color,
    );

    let clicked = resp.clicked();
    let _ = resp.on_hover_text(action.label);
    clicked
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
    fn empty_group_renders_nothing_and_returns_none() {
        let ctx = Context::default();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            assert_eq!(
                icon_action_group(ui, Id::unique("empty_group"), WorkbenchTheme::Dark, &[]),
                None
            );
        });
        out.textures_delta.clear();
        assert_eq!(out.shapes, [] as [eframe::egui::epaint::ClippedShape; 0]);
    }

    #[test]
    fn keyboard_activates_enabled_actions_and_skips_disabled() {
        let actions = [
            IconAction {
                id: 10,
                icon: WorkbenchIcon::Search,
                label: "Find",
                selected: true,
                enabled: true,
            },
            IconAction {
                id: 20,
                icon: WorkbenchIcon::Terminal,
                label: "Terminal (disabled)",
                selected: false,
                enabled: false,
            },
            IconAction {
                id: 30,
                icon: WorkbenchIcon::Settings,
                label: "Settings",
                selected: false,
                enabled: true,
            },
        ];
        let ctx = Context::default();
        let draw = |theme, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(240.0, 60.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = icon_action_group(ui, Id::unique("icon_grp"), theme, &actions);
                },
            );
            out.textures_delta.clear();
            got
        };

        assert_eq!(draw(WorkbenchTheme::Light, vec![]), None);
        assert_eq!(draw(WorkbenchTheme::Light, vec![key_press(Key::Tab)]), None);
        assert_eq!(
            draw(WorkbenchTheme::Light, vec![key_press(Key::Enter)]),
            Some(10)
        );
        // Next Tab skips disabled item 20 and lands on enabled item 30.
        assert_eq!(draw(WorkbenchTheme::Dark, vec![key_press(Key::Tab)]), None);
        assert_eq!(
            draw(WorkbenchTheme::Dark, vec![key_press(Key::Space)]),
            Some(30)
        );
    }
}

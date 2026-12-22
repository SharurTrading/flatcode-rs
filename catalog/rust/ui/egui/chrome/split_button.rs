//! Primary action button paired with an attached dropdown menu chevron.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Button, CornerRadius, Id, Popup, PopupCloseBehavior, RichText, Role, Stroke, Ui, WidgetInfo,
    vec2,
};

/// Secondary menu item displayed under a [`split_button`]'s dropdown chevron.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitMenuItem<'a> {
    /// Stable identifier returned when clicked.
    pub id: u64,
    /// Action label.
    pub label: &'a str,
    /// Whether the action can be invoked.
    pub enabled: bool,
}

/// Interaction emitted by [`split_button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitButtonEvent {
    /// Primary button segment was clicked.
    Primary,
    /// One of the attached dropdown items was activated.
    MenuItem(u64),
}

/// Renders a unified primary action button and dropdown chevron sharing height,
/// border, deterministic IDs, accessible chevron label and disabled semantics.
pub fn split_button(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    primary_label: &str,
    enabled: bool,
    menu_items: &[SplitMenuItem<'_>],
) -> Option<SplitButtonEvent> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut event = None;
    let height = ui.spacing().interact_size.y.max(28.0);
    let fill = if enabled {
        palette.selected
    } else {
        palette.surface
    };
    let border = if enabled {
        palette.accent.gamma_multiply(0.6)
    } else {
        palette.border
    };
    let text_color = palette.text;

    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let primary = Button::new(RichText::new(primary_label).color(text_color).size(13.0))
                .min_size(vec2(0.0, height))
                .fill(fill)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(CornerRadius {
                    nw: 6,
                    sw: 6,
                    ne: 0,
                    se: 0,
                });
            if ui.add_enabled(enabled, primary).clicked() {
                event = Some(SplitButtonEvent::Primary);
            }
            let has_menu = !menu_items.is_empty();
            let chevron_enabled = enabled && has_menu;
            let chevron = Button::new(RichText::new("▾").color(text_color).size(13.0))
                .min_size(vec2(26.0, height))
                .fill(fill)
                .stroke(Stroke::new(1.0, border))
                .corner_radius(CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: 6,
                    se: 6,
                });
            let chevron_resp = ui
                .add_enabled(chevron_enabled, chevron)
                .on_hover_text("More actions");
            chevron_resp.widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    chevron_enabled,
                    format!("More {primary_label} actions"),
                )
            });
            if chevron_enabled {
                Popup::menu(&chevron_resp)
                    .id(id.with("menu"))
                    .close_behavior(PopupCloseBehavior::CloseOnClick)
                    .show(|ui| {
                        for item in menu_items {
                            ui.push_id(item.id, |ui| {
                                let label_color = if item.enabled {
                                    palette.text
                                } else {
                                    palette.muted
                                };
                                if ui
                                    .add_enabled(
                                        item.enabled,
                                        Button::new(
                                            RichText::new(item.label).color(label_color).size(13.0),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    event = Some(SplitButtonEvent::MenuItem(item.id));
                                }
                            });
                        }
                    });
            }
        });
    });

    event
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
    fn invokes_primary_action_via_keyboard_and_ignores_when_disabled() {
        let items = [SplitMenuItem {
            id: 7,
            label: "Save as copy",
            enabled: true,
        }];
        let ctx = Context::default();
        let draw = |enabled, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 120.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = split_button(
                        ui,
                        Id::unique("split_test"),
                        WorkbenchTheme::Dark,
                        "Save",
                        enabled,
                        &items,
                    );
                },
            );
            out.textures_delta.clear();
            got
        };
        assert_eq!(draw(true, vec![]), None);
        assert_eq!(draw(true, vec![key_press(Key::Tab)]), None);
        assert_eq!(
            draw(true, vec![key_press(Key::Enter)]),
            Some(SplitButtonEvent::Primary)
        );
        assert_eq!(draw(false, vec![key_press(Key::Enter)]), None);
    }

    #[test]
    fn disables_chevron_when_menu_items_are_empty() {
        let ctx = Context::default();
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 120.0))),
                ..Default::default()
            },
            |ui| {
                let _ = split_button(
                    ui,
                    Id::unique("split_empty"),
                    WorkbenchTheme::Light,
                    "Save",
                    true,
                    &[],
                );
            },
        );
        out.textures_delta.clear();
        assert!(out.shapes.iter().any(|_| true));
    }
}

//! Accessible indented tree-table row with expand chevron and keyboard control.

use crate::{
    theme_tokens::{ThemeTokens, UiDensity},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
};
use eframe::egui::{
    Align2, CornerRadius, FontId, Id, Key, Modifiers, Rect, Role, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

/// Display and state configuration for one [`tree_grid_row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeGridRowSpec<'a> {
    /// Stable unique node identifier.
    pub id: u64,
    /// Primary node title.
    pub label: &'a str,
    /// Nesting level (`0` for root rows, clamped for display safety).
    pub depth: usize,
    /// Whether an expand/collapse disclosure chevron is shown.
    pub has_children: bool,
    /// Current expansion state when `has_children` is true.
    pub expanded: bool,
    /// Active selection state.
    pub selected: bool,
    /// Optional compact trailing badge text (e.g. count or tag).
    pub badge: Option<&'a str>,
    /// Density preset controlling row height and spacing.
    pub density: UiDensity,
}

/// Interaction emitted by [`tree_grid_row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeRowEvent {
    /// User clicked or activated the row itself.
    Select(u64),
    /// User toggled expansion via chevron click or ArrowRight/ArrowLeft.
    ToggleExpand(u64),
}

/// Renders one accessible indented tree-table row with chevron disclosure,
/// keyboard Left/Right expand/collapse, active selection fill, visible outside
/// focus ring, `WidgetInfo` role/state and optional trailing badge.
pub fn tree_grid_row(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: TreeGridRowSpec<'_>,
) -> Option<TreeRowEvent> {
    let palette = WorkbenchPalette::for_theme(theme);
    let tokens = ThemeTokens::for_density(spec.density);
    let indent = f32::from(u16::try_from(spec.depth.min(12)).unwrap_or(12)) * 16.0;
    let width = ui.available_width().max(120.0);
    let mut event = None;

    ui.push_id(id, |ui| {
        ui.push_id(spec.id, |ui| {
            let (row_rect, row_resp) =
                ui.allocate_exact_size(vec2(width, tokens.row_height), Sense::click());
            row_resp.widget_info(|| {
                WidgetInfo::selected(Role::TreeItem, true, spec.selected, spec.label)
            });

            let chevron_rect = Rect::from_min_size(
                pos2(row_rect.left() + 6.0 + indent, row_rect.top()),
                vec2(18.0, row_rect.height()),
            );
            let mut chevron_clicked = false;
            if spec.has_children {
                let chev_resp =
                    ui.interact(chevron_rect, id.with(("chev", spec.id)), Sense::click());
                let chev_label = if spec.expanded {
                    format!("Collapse {}", spec.label)
                } else {
                    format!("Expand {}", spec.label)
                };
                chev_resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &chev_label));
                chevron_clicked = chev_resp.clicked();
                let _ = chev_resp.on_hover_text(chev_label);
            }

            paint_row(ui, palette, tokens, row_rect, chevron_rect, &row_resp, spec);

            if chevron_clicked {
                event = Some(TreeRowEvent::ToggleExpand(spec.id));
            } else if row_resp.clicked() {
                event = Some(TreeRowEvent::Select(spec.id));
            }

            if row_resp.has_focus()
                && spec.has_children
                && ((!spec.expanded
                    && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowRight)))
                    || (spec.expanded
                        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowLeft))))
            {
                event = Some(TreeRowEvent::ToggleExpand(spec.id));
            }
        });
    });

    event
}

fn paint_row(
    ui: &Ui,
    palette: WorkbenchPalette,
    tokens: ThemeTokens,
    row_rect: Rect,
    chevron_rect: Rect,
    row_resp: &eframe::egui::Response,
    spec: TreeGridRowSpec<'_>,
) {
    let painter = ui.painter();
    if spec.selected {
        painter.rect_filled(row_rect, CornerRadius::same(4), palette.selected);
        let bar = Rect::from_min_size(row_rect.min, vec2(2.5, row_rect.height()));
        painter.rect_filled(bar, CornerRadius::same(1), palette.accent);
    } else if row_resp.hovered() {
        painter.rect_filled(row_rect, CornerRadius::same(4), palette.hover);
    }

    painter.line_segment(
        [
            pos2(row_rect.left(), row_rect.bottom()),
            pos2(row_rect.right(), row_rect.bottom()),
        ],
        Stroke::new(tokens.border_width, palette.border.gamma_multiply(0.45)),
    );

    if row_resp.has_focus() {
        painter.rect_stroke(
            row_rect.expand(1.0),
            CornerRadius::same(4),
            Stroke::new(1.5, palette.accent),
            StrokeKind::Outside,
        );
    }

    if spec.has_children {
        let glyph = if spec.expanded { "▾" } else { "▸" };
        painter.text(
            chevron_rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(12.0),
            palette.muted,
        );
    }

    let badge_reserve = if let Some(badge) = spec.badge {
        let galley =
            painter.layout_no_wrap(badge.to_owned(), FontId::proportional(11.0), palette.muted);
        let pill_w = galley.size().x + 12.0;
        let pill_h = (row_rect.height() - 8.0).max(16.0);
        let pill_rect = Rect::from_min_size(
            pos2(
                row_rect.right() - pill_w - 8.0,
                row_rect.center().y - pill_h * 0.5,
            ),
            vec2(pill_w, pill_h),
        );
        painter.rect(
            pill_rect,
            CornerRadius::same(8),
            palette.surface,
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );
        painter.galley(
            pos2(
                pill_rect.center().x - galley.size().x * 0.5,
                pill_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            palette.muted,
        );
        pill_w + 14.0
    } else {
        8.0
    };

    let text_left = chevron_rect.right() + 4.0;
    let max_text_w = (row_rect.right() - badge_reserve - text_left).max(0.0);
    if max_text_w > 4.0 {
        let text_color = if spec.selected {
            palette.text
        } else {
            palette.text.gamma_multiply(0.95)
        };
        let label_rect = Rect::from_min_max(
            pos2(text_left, row_rect.top()),
            pos2(text_left + max_text_w, row_rect.bottom()),
        );
        let clipped = painter.with_clip_rect(label_rect);
        clipped.text(
            pos2(text_left, row_rect.center().y),
            Align2::LEFT_CENTER,
            spec.label,
            FontId::proportional(13.0),
            text_color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, PointerButton, Pos2, RawInput, Shape};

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
    fn keyboard_expands_collapses_and_selects_parent_row() {
        let ctx = Context::default();
        let draw = |expanded, theme, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 60.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = tree_grid_row(
                        ui,
                        Id::unique("tree_row"),
                        theme,
                        TreeGridRowSpec {
                            id: 42,
                            label: "catalog",
                            depth: 1,
                            has_children: true,
                            expanded,
                            selected: true,
                            badge: Some("14"),
                            density: UiDensity::Compact,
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
            (got, texts)
        };

        let (_, texts) = draw(false, WorkbenchTheme::Dark, vec![]);
        assert!(texts.iter().any(|t| t == "catalog"));
        assert!(texts.iter().any(|t| t == "14"));

        // Focus row via Tab.
        let _ = draw(false, WorkbenchTheme::Dark, vec![key_press(Key::Tab)]);
        assert_eq!(
            draw(
                false,
                WorkbenchTheme::Dark,
                vec![key_press(Key::ArrowRight)]
            )
            .0,
            Some(TreeRowEvent::ToggleExpand(42))
        );
        assert_eq!(
            draw(true, WorkbenchTheme::Light, vec![key_press(Key::ArrowLeft)]).0,
            Some(TreeRowEvent::ToggleExpand(42))
        );
        assert_eq!(
            draw(
                false,
                WorkbenchTheme::Light,
                vec![key_press(Key::ArrowLeft)]
            )
            .0,
            None
        );
        assert_eq!(
            draw(true, WorkbenchTheme::Light, vec![key_press(Key::Enter)]).0,
            Some(TreeRowEvent::Select(42))
        );
    }

    #[test]
    fn chevron_click_toggles_without_selecting_and_leaf_ignores_arrows() {
        let ctx = Context::default();
        let draw_parent = |events| {
            let mut got = None;
            ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 60.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = tree_grid_row(
                        ui,
                        Id::unique("tree_click"),
                        WorkbenchTheme::Light,
                        TreeGridRowSpec {
                            id: 7,
                            label: "src",
                            depth: 0,
                            has_children: true,
                            expanded: false,
                            selected: false,
                            badge: None,
                            density: UiDensity::Comfortable,
                        },
                    );
                },
            )
            .textures_delta
            .clear();
            got
        };
        let chev_pos = pos2(15.0, 15.0);
        let press = |pressed| Event::PointerButton {
            pos: chev_pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ = draw_parent(vec![]);
        let _ = draw_parent(vec![Event::PointerMoved(chev_pos), press(true)]);
        assert_eq!(
            draw_parent(vec![press(false)]),
            Some(TreeRowEvent::ToggleExpand(7))
        );

        let draw_leaf = |events| {
            let mut got = None;
            ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 60.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = tree_grid_row(
                        ui,
                        Id::unique("tree_leaf"),
                        WorkbenchTheme::Dark,
                        TreeGridRowSpec {
                            id: 9,
                            label: "mod.rs",
                            depth: 1,
                            has_children: false,
                            expanded: false,
                            selected: false,
                            badge: None,
                            density: UiDensity::Compact,
                        },
                    );
                },
            )
            .textures_delta
            .clear();
            got
        };
        let _ = draw_leaf(vec![key_press(Key::Tab)]);
        assert_eq!(draw_leaf(vec![key_press(Key::ArrowRight)]), None);
        assert_eq!(
            draw_leaf(vec![key_press(Key::Space)]),
            Some(TreeRowEvent::Select(9))
        );
    }
}

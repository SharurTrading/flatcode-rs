//! Single-row breadcrumb bar that collapses middle segments into an overflow menu.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Align, Button, Id, Label, Layout, Popup, PopupCloseBehavior, RichText, Role, TextStyle, Ui,
    WidgetInfo, vec2,
};

/// One clickable ancestor segment in [`breadcrumb_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrumbItem<'a> {
    /// Stable host-owned location identifier.
    pub id: u64,
    /// Display text for this segment.
    pub label: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CrumbPlan {
    All,
    Collapsed { show_first: bool, tail_start: usize },
}

fn usize_to_f32(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

fn plan_visible_crumbs(
    ancestor_widths: &[f32],
    current_width: f32,
    sep_width: f32,
    overflow_width: f32,
    max_width: f32,
) -> CrumbPlan {
    let count = ancestor_widths.len();
    if count == 0 {
        return CrumbPlan::All;
    }
    let seps = |n: usize| sep_width * usize_to_f32(n);
    let total = ancestor_widths.iter().copied().sum::<f32>() + current_width + seps(count);
    if total <= max_width {
        return CrumbPlan::All;
    }

    let first_w = ancestor_widths.first().copied().unwrap_or(0.0);
    // Keep the root segment and the longest suffix that fits alongside the overflow trigger.
    let mut best_with_first = None;
    let mut tail_sum = 0.0_f32;
    let mut tail_count = 0_usize;
    for start in (1..=count).rev() {
        let needed = first_w
            + overflow_width
            + tail_sum
            + current_width
            + seps(tail_count.saturating_add(2));
        if needed <= max_width {
            best_with_first = Some(start);
        } else {
            break;
        }
        if let Some(prev_idx) = start.checked_sub(1)
            && let Some(prev_w) = ancestor_widths.get(prev_idx)
        {
            tail_sum += *prev_w;
            tail_count = tail_count.saturating_add(1);
        }
    }
    if let Some(tail_start) = best_with_first
        && tail_start > 1
    {
        return CrumbPlan::Collapsed {
            show_first: true,
            tail_start,
        };
    }

    // Ultra-narrow fallback: drop the leading root and retain as much tail as fits.
    let mut tail_only_start = count;
    let mut used_tail = 0.0_f32;
    let mut used_count = 0_usize;
    for idx in (0..count).rev() {
        let w = ancestor_widths.get(idx).copied().unwrap_or(0.0);
        let next_count = used_count.saturating_add(1);
        let needed =
            overflow_width + used_tail + w + current_width + seps(next_count.saturating_add(1));
        if needed <= max_width {
            used_tail += w;
            used_count = next_count;
            tail_only_start = idx;
        } else {
            break;
        }
    }
    CrumbPlan::Collapsed {
        show_first: false,
        tail_start: tail_only_start,
    }
}

fn measure_text(ui: &Ui, text: &str, font: &eframe::egui::FontId, pad: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), ui.visuals().text_color())
        .size()
        .x
        + pad
}

fn render_crumb_button(ui: &mut Ui, palette: WorkbenchPalette, item: CrumbItem<'_>) -> bool {
    ui.push_id(item.id, |ui| {
        let resp = ui
            .add(
                Button::new(RichText::new(item.label).size(12.5).color(palette.muted))
                    .frame(false)
                    .min_size(vec2(0.0, 22.0)),
            )
            .on_hover_text(item.label);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, item.label));
        resp.clicked()
    })
    .inner
}

fn render_separator(ui: &mut Ui, palette: WorkbenchPalette) {
    ui.add(Label::new(RichText::new("›").size(12.5).color(palette.muted)).selectable(false));
}

fn render_overflow_menu(
    ui: &mut Ui,
    menu_id: Id,
    palette: WorkbenchPalette,
    hidden: &[CrumbItem<'_>],
) -> Option<u64> {
    let mut selected = None;
    let tooltip = if hidden.len() == 1 {
        "Show 1 hidden path segment".to_owned()
    } else {
        format!("Show {} hidden path segments", hidden.len())
    };
    let trigger = ui
        .add(
            Button::new(RichText::new("⋯").size(12.5).color(palette.muted))
                .frame(false)
                .min_size(vec2(22.0, 22.0)),
        )
        .on_hover_text(&tooltip);
    trigger.widget_info(|| WidgetInfo::labeled(Role::Button, true, &tooltip));
    Popup::menu(&trigger)
        .id(menu_id)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            for item in hidden {
                ui.push_id(item.id, |ui| {
                    let entry = ui.add(
                        Button::new(RichText::new(item.label).size(12.5).color(palette.text))
                            .frame(false),
                    );
                    entry.widget_info(|| WidgetInfo::labeled(Role::Button, true, item.label));
                    if entry.clicked() {
                        selected = Some(item.id);
                    }
                });
            }
        });
    selected
}

/// Renders a compact single-row breadcrumb bar with clickable ancestors,
/// chevron separators, and narrow-width overflow collapsing middle segments
/// into an accessible menu.
pub fn breadcrumb_bar(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    ancestors: &[CrumbItem<'_>],
    current: &str,
) -> Option<u64> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut activated = None;
    let font = TextStyle::Button.resolve(ui.style());
    let btn_pad = ui.spacing().button_padding.x.mul_add(2.0, 0.0);
    let item_gap = 4.0_f32;
    let sep_w = measure_text(ui, "›", &font, item_gap * 2.0);
    let overflow_w = measure_text(ui, "⋯", &font, btn_pad).max(24.0);
    let current_w = measure_text(ui, current, &font, 4.0);
    let widths: Vec<f32> = ancestors
        .iter()
        .map(|item| measure_text(ui, item.label, &font, btn_pad))
        .collect();
    let max_width = ui.available_width().max(0.0);
    let plan = plan_visible_crumbs(&widths, current_w, sep_w, overflow_w, max_width);

    ui.push_id(id, |ui| {
        ui.allocate_ui_with_layout(
            vec2(max_width, 26.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = item_gap;
                match plan {
                    CrumbPlan::All => {
                        for item in ancestors {
                            if render_crumb_button(ui, palette, *item) {
                                activated = Some(item.id);
                            }
                            render_separator(ui, palette);
                        }
                    }
                    CrumbPlan::Collapsed {
                        show_first,
                        tail_start,
                    } => {
                        let hidden_start = usize::from(show_first);
                        if show_first && let Some(first) = ancestors.first() {
                            if render_crumb_button(ui, palette, *first) {
                                activated = Some(first.id);
                            }
                            render_separator(ui, palette);
                        }
                        if let Some(hidden) = ancestors.get(hidden_start..tail_start)
                            && !hidden.is_empty()
                        {
                            if let Some(picked) =
                                render_overflow_menu(ui, id.with("overflow"), palette, hidden)
                            {
                                activated = Some(picked);
                            }
                            render_separator(ui, palette);
                        }
                        if let Some(tail) = ancestors.get(tail_start..) {
                            for item in tail {
                                if render_crumb_button(ui, palette, *item) {
                                    activated = Some(item.id);
                                }
                                render_separator(ui, palette);
                            }
                        }
                    }
                }
                let current_resp = ui.add(
                    Label::new(
                        RichText::new(current)
                            .size(12.5)
                            .strong()
                            .color(palette.text),
                    )
                    .truncate(),
                );
                current_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, current));
            },
        );
    });

    activated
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

    fn collect_texts(shapes: &[eframe::egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn plan_collapses_middle_first_then_root_on_narrow_widths() {
        let widths = [50.0, 60.0, 70.0, 80.0];
        assert_eq!(
            plan_visible_crumbs(&widths, 60.0, 12.0, 26.0, 500.0),
            CrumbPlan::All
        );
        assert_eq!(
            plan_visible_crumbs(&widths, 60.0, 12.0, 26.0, 260.0),
            CrumbPlan::Collapsed {
                show_first: true,
                tail_start: 3,
            }
        );
        assert_eq!(
            plan_visible_crumbs(&widths, 60.0, 12.0, 26.0, 110.0),
            CrumbPlan::Collapsed {
                show_first: false,
                tail_start: 4,
            }
        );
    }

    #[test]
    fn wide_bar_activates_ancestor_and_narrow_bar_collapses_to_overflow() {
        let ancestors = [
            CrumbItem {
                id: 1,
                label: "Workspace",
            },
            CrumbItem {
                id: 2,
                label: "Analytics",
            },
            CrumbItem {
                id: 3,
                label: "Quarterly",
            },
            CrumbItem {
                id: 4,
                label: "Regions",
            },
        ];
        let ctx = Context::default();
        let draw = |width, theme, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 40.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = breadcrumb_bar(
                        ui,
                        Id::unique("crumb_test"),
                        theme,
                        &ancestors,
                        "Summary.rs",
                    );
                },
            );
            out.textures_delta.clear();
            (got, collect_texts(&out.shapes))
        };

        let (_, wide_texts) = draw(680.0, WorkbenchTheme::Dark, vec![]);
        assert!(wide_texts.iter().any(|t| t == "Analytics"));
        assert!(wide_texts.iter().any(|t| t == "Summary.rs"));
        assert!(!wide_texts.iter().any(|t| t == "⋯"));

        let _ = draw(680.0, WorkbenchTheme::Dark, vec![key_press(Key::Tab)]);
        let (activated, _) = draw(680.0, WorkbenchTheme::Dark, vec![key_press(Key::Enter)]);
        assert_eq!(activated, Some(1));

        let (_, narrow_texts) = draw(210.0, WorkbenchTheme::Light, vec![]);
        assert!(narrow_texts.iter().any(|t| t == "⋯"));
        assert!(narrow_texts.iter().any(|t| t == "Summary.rs"));
        assert!(!narrow_texts.iter().any(|t| t == "Analytics"));
    }
}

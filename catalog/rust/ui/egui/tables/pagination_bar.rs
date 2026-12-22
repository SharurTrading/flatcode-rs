//! Compact wrapping footer pagination bar with boundary-disabled navigation.

use crate::{
    theme_tokens::{ThemeTokens, UiDensity},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
};
use eframe::egui::{
    Button, ComboBox, CornerRadius, Id, RichText, Role, Stroke, Ui, WidgetInfo, vec2,
};

/// Current pagination inputs passed to [`pagination_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationState {
    /// Zero-based active page index.
    pub page: usize,
    /// Number of rows displayed per page.
    pub page_size: usize,
    /// Total rows across all pages.
    pub total_items: usize,
}

impl PaginationState {
    /// Total number of pages (`0` when `total_items == 0`).
    #[must_use]
    pub const fn page_count(self) -> usize {
        if self.total_items == 0 {
            return 0;
        }
        let size = if self.page_size == 0 {
            1
        } else {
            self.page_size
        };
        self.total_items.div_ceil(size)
    }

    /// Active page index clamped to the valid range `0..page_count`.
    #[must_use]
    pub fn clamped_page(self) -> usize {
        let count = self.page_count();
        if count == 0 {
            0
        } else {
            self.page.min(count.saturating_sub(1))
        }
    }

    /// One-based inclusive `(start, end)` display bounds, or `(0, 0)` when empty.
    #[must_use]
    pub fn display_range(self) -> (usize, usize) {
        if self.total_items == 0 {
            return (0, 0);
        }
        let size = self.page_size.max(1);
        let start_zero = self.clamped_page().saturating_mul(size);
        let start = start_zero.saturating_add(1);
        let end = start_zero.saturating_add(size).min(self.total_items);
        (start, end)
    }

    /// Formats the compact summary label (e.g. `"1–25 of 240"` or `"0 of 0"`).
    #[must_use]
    pub fn range_label(self) -> String {
        if self.total_items == 0 {
            return "0 of 0".to_owned();
        }
        let (start, end) = self.display_range();
        format!("{start}\u{2013}{end} of {}", self.total_items)
    }
}

/// User request emitted by [`pagination_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationEvent {
    /// Navigate to a zero-based page index.
    Page(usize),
    /// Change the number of rows shown per page.
    PageSize(usize),
}

/// Renders a compact footer pagination bar (`"1–25 of 240"`, First/Prev/Next/Last
/// buttons, page indicator and optional page-size selector) that disables boundary
/// controls cleanly and wraps on narrow viewports.
pub fn pagination_bar(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    state: PaginationState,
    page_sizes: &[usize],
) -> Option<PaginationEvent> {
    let palette = WorkbenchPalette::for_theme(theme);
    let tokens = ThemeTokens::for_density(UiDensity::Compact);
    let total_pages = state.page_count();
    let current = state.clamped_page();
    let can_prev = total_pages > 0 && current > 0;
    let can_next = total_pages > 0 && current.saturating_add(1) < total_pages;
    let last_page = total_pages.saturating_sub(1);
    let mut event = None;

    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(tokens.gap_x, tokens.gap_y);
            ui.label(
                RichText::new(state.range_label())
                    .size(12.0)
                    .color(palette.muted),
            );

            if !page_sizes.is_empty() {
                let mut selected_size = state.page_size;
                ComboBox::from_id_salt(id.with("page_size"))
                    .selected_text(format!("{selected_size} / page"))
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for &size in page_sizes {
                            if ui
                                .selectable_value(
                                    &mut selected_size,
                                    size,
                                    format!("{size} / page"),
                                )
                                .clicked()
                                && size != state.page_size
                            {
                                event = Some(PaginationEvent::PageSize(size));
                            }
                        }
                    });
            }

            if nav_button(ui, palette, "«", "First page", can_prev) {
                event = Some(PaginationEvent::Page(0));
            }
            if nav_button(ui, palette, "‹", "Previous page", can_prev) {
                event = Some(PaginationEvent::Page(current.saturating_sub(1)));
            }
            let page_text = if total_pages == 0 {
                "Page 0 / 0".to_owned()
            } else {
                format!("Page {} / {total_pages}", current.saturating_add(1))
            };
            ui.label(RichText::new(page_text).size(12.0).color(palette.text));
            if nav_button(ui, palette, "›", "Next page", can_next) {
                event = Some(PaginationEvent::Page(current.saturating_add(1)));
            }
            if nav_button(ui, palette, "»", "Last page", can_next) {
                event = Some(PaginationEvent::Page(last_page));
            }
        });
    });

    event
}

fn nav_button(
    ui: &mut Ui,
    palette: WorkbenchPalette,
    glyph: &str,
    label: &str,
    enabled: bool,
) -> bool {
    let color = if enabled { palette.text } else { palette.muted };
    let resp = ui
        .add_enabled(
            enabled,
            Button::new(RichText::new(glyph).size(13.0).color(color))
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(CornerRadius::same(5))
                .min_size(vec2(26.0, 24.0)),
        )
        .on_hover_text(label);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    resp.clicked() && enabled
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
    fn computes_ranges_and_clamps_page_bounds() {
        let empty = PaginationState {
            page: 3,
            page_size: 25,
            total_items: 0,
        };
        assert_eq!(empty.page_count(), 0);
        assert_eq!(empty.range_label(), "0 of 0");

        let exact = PaginationState {
            page: 1,
            page_size: 25,
            total_items: 50,
        };
        assert_eq!(exact.page_count(), 2);
        assert_eq!(exact.range_label(), "26\u{2013}50 of 50");

        let last = PaginationState {
            page: 99,
            page_size: 25,
            total_items: 240,
        };
        assert_eq!(last.page_count(), 10);
        assert_eq!(last.clamped_page(), 9);
        assert_eq!(last.range_label(), "226\u{2013}240 of 240");
    }

    #[test]
    fn disables_boundary_buttons_and_navigates_via_keyboard() {
        let ctx = Context::default();
        let draw = |state, width, theme, events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 96.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = pagination_bar(ui, Id::unique("pg_bar"), theme, state, &[]);
                },
            );
            out.textures_delta.clear();
            (got, collect_texts(&out.shapes))
        };

        let first = PaginationState {
            page: 0,
            page_size: 25,
            total_items: 240,
        };
        let (_, texts) = draw(first, 520.0, WorkbenchTheme::Dark, vec![]);
        assert!(texts.iter().any(|t| t == "1\u{2013}25 of 240"));
        assert!(texts.iter().any(|t| t == "Page 1 / 10"));

        // On page 0, First/Prev are disabled so the first Tab stop is Next (page 1).
        let _ = draw(
            first,
            520.0,
            WorkbenchTheme::Dark,
            vec![key_press(Key::Tab)],
        );
        assert_eq!(
            draw(
                first,
                520.0,
                WorkbenchTheme::Dark,
                vec![key_press(Key::Enter)]
            )
            .0,
            Some(PaginationEvent::Page(1))
        );

        // On narrow width the summary stays visible and empty data disables all buttons.
        let empty = PaginationState {
            page: 0,
            page_size: 25,
            total_items: 0,
        };
        let (ev, narrow_texts) = draw(
            empty,
            220.0,
            WorkbenchTheme::Light,
            vec![key_press(Key::Enter)],
        );
        assert_eq!(ev, None);
        assert!(narrow_texts.iter().any(|t| t == "0 of 0"));
    }
}

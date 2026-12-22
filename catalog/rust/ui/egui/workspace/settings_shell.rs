//! Searchable desktop settings shell with category rail, modified filter and save bar.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    segmented_control::{SegmentOption, segmented_control},
    status_line::{StatusLine, status_line},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{
    Align, Button, ComboBox, Frame, Id, Layout, Margin, Panel, RichText, ScrollArea, Stroke,
    TextEdit, Ui, UiBuilder,
};
use std::borrow::Cow;

/// One settings category shown in the sidebar rail or narrow category selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsCategory<'a> {
    /// Stable unique category identifier.
    pub id: u64,
    /// Concise category label.
    pub label: &'a str,
    /// Number of modified settings inside this category.
    pub modified_count: usize,
}

/// Persistent UI state for [`settings_shell`].
#[derive(Clone, Debug, Default)]
pub struct SettingsShellState {
    /// Active theme.
    pub theme: WorkbenchTheme,
    /// Currently selected category ID.
    pub active_category: u64,
    /// Live search query filtering setting rows.
    pub query: String,
    /// When `true`, caller should show only modified settings.
    pub modified_only: bool,
}

/// Host-handled actions emitted by [`settings_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsShellResponse {
    /// User toggled appearance theme.
    pub theme_toggled: bool,
    /// User selected a different category.
    pub category_changed: Option<u64>,
    /// User clicked Save changes.
    pub save: bool,
    /// User clicked Discard changes.
    pub discard: bool,
}

fn category_label(cat: SettingsCategory<'_>) -> Cow<'_, str> {
    if cat.modified_count > 0 {
        Cow::Owned(format!("{} ({})", cat.label, cat.modified_count))
    } else {
        Cow::Borrowed(cat.label)
    }
}

/// Renders a clean desktop settings workspace with single-row chrome, live
/// search, modified-only switch, scrollable category sidebar (falling back to a
/// selector below `700pt`) and fixed-height conditional Save/Discard footer.
pub fn settings_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut SettingsShellState,
    categories: &[SettingsCategory<'_>],
    unsaved_count: usize,
    status: StatusLine<'_>,
    content: impl FnOnce(&mut Ui),
) -> SettingsShellResponse {
    ui.push_id(id, |ui| {
        ui.set_style(workbench_style(state.theme));
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = SettingsShellResponse::default();
        let narrow = ui.available_width() < 700.0;

        render_chrome(ui, id, state, palette, &mut response);
        render_footer(ui, id, unsaved_count, status, palette, &mut response);
        if !narrow && !categories.is_empty() {
            render_sidebar(ui, id, state, categories, palette, &mut response);
        }

        Frame::new()
            .fill(palette.canvas)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.take_available_space();
                ScrollArea::vertical()
                    .id_salt(id.with("body"))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if narrow && !categories.is_empty() {
                            let active_text = categories
                                .iter()
                                .find(|c| c.id == state.active_category)
                                .map_or(Cow::Borrowed("Category"), |c| category_label(*c));
                            ComboBox::from_id_salt(id.with("narrow_cats"))
                                .selected_text(active_text.as_ref())
                                .show_ui(ui, |ui| {
                                    for cat in categories {
                                        let label = category_label(*cat);
                                        if ui
                                            .selectable_label(
                                                cat.id == state.active_category,
                                                label.as_ref(),
                                            )
                                            .clicked()
                                            && cat.id != state.active_category
                                        {
                                            state.active_category = cat.id;
                                            response.category_changed = Some(cat.id);
                                        }
                                    }
                                });
                            ui.add_space(10.0);
                        }
                        content(ui);
                    });
            });

        response
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut SettingsShellState,
    palette: WorkbenchPalette,
    response: &mut SettingsShellResponse,
) {
    Panel::top(id.with("chrome"))
        .exact_size(40.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(Margin::symmetric(10, 4)),
        )
        .show(ui, |ui| {
            let mac_inset = if cfg!(target_os = "macos")
                && !ui.input(|i| i.viewport().fullscreen == Some(true))
            {
                (80.0 - ui.cursor().left()).max(0.0)
            } else {
                0.0
            };
            window_actions(ui, |ui| {
                let icon = match state.theme {
                    WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                    WorkbenchTheme::Light => WorkbenchIcon::Moon,
                };
                if workbench_icon_button(ui, icon, "Toggle theme", false).clicked() {
                    state.theme = state.theme.toggled();
                    response.theme_toggled = true;
                    ui.ctx().request_repaint();
                }
                let mut left = ui.available_rect_before_wrap();
                left.min.x = left.min.x.max(ui.max_rect().left() + mac_inset);
                if left.width() > 80.0 {
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(left)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            let search_w = (ui.available_width() * 0.5).clamp(80.0, 240.0);
                            ui.add_sized(
                                [search_w, 26.0],
                                TextEdit::singleline(&mut state.query)
                                    .hint_text("Search settings…"),
                            );
                            if ui.available_width() > 130.0 {
                                let opts = [
                                    SegmentOption {
                                        id: 0,
                                        label: "All",
                                        enabled: true,
                                    },
                                    SegmentOption {
                                        id: 1,
                                        label: "Modified",
                                        enabled: true,
                                    },
                                ];
                                let active = u64::from(state.modified_only);
                                if let Some(next) = segmented_control(
                                    ui,
                                    id.with("mod_filter"),
                                    state.theme,
                                    &opts,
                                    active,
                                ) {
                                    state.modified_only = next == 1;
                                }
                            }
                        },
                    );
                }
            });
        });
}

fn render_footer(
    ui: &mut Ui,
    id: Id,
    unsaved_count: usize,
    status: StatusLine<'_>,
    palette: WorkbenchPalette,
    response: &mut SettingsShellResponse,
) {
    Panel::bottom(id.with("bottom"))
        .exact_size(36.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(Margin::symmetric(12, 5)),
        )
        .show(ui, |ui| {
            if unsaved_count > 0 {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{unsaved_count} unsaved change(s)"))
                            .size(12.5)
                            .color(palette.accent),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                Button::new(RichText::new("Save").color(palette.text))
                                    .fill(palette.selected)
                                    .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.6))),
                            )
                            .clicked()
                        {
                            response.save = true;
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Discard").color(palette.muted))
                                    .frame(false),
                            )
                            .clicked()
                        {
                            response.discard = true;
                        }
                    });
                });
            } else {
                status_line(ui, status);
            }
        });
}

fn render_sidebar(
    ui: &mut Ui,
    id: Id,
    state: &mut SettingsShellState,
    categories: &[SettingsCategory<'_>],
    palette: WorkbenchPalette,
    response: &mut SettingsShellResponse,
) {
    Panel::left(id.with("cats"))
        .exact_size(190.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(Margin::same(10)),
        )
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(id.with("cats_scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for cat in categories {
                        ui.push_id(cat.id, |ui| {
                            let selected = cat.id == state.active_category;
                            let label = category_label(*cat);
                            let btn = Button::new(RichText::new(label.as_ref()).size(13.0).color(
                                if selected {
                                    palette.text
                                } else {
                                    palette.muted
                                },
                            ))
                            .fill(if selected {
                                palette.selected
                            } else {
                                palette.sidebar
                            })
                            .frame(true)
                            .stroke(Stroke::NONE);
                            if ui.add_sized([ui.available_width(), 28.0], btn).clicked()
                                && !selected
                            {
                                state.active_category = cat.id;
                                response.category_changed = Some(cat.id);
                            }
                        });
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_line::StatusLevel;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};

    #[test]
    fn switches_between_sidebar_and_narrow_combo_and_shows_unsaved_bar_conditionally() {
        let cats = [
            SettingsCategory {
                id: 1,
                label: "Appearance",
                modified_count: 1,
            },
            SettingsCategory {
                id: 2,
                label: "Shortcuts",
                modified_count: 0,
            },
        ];
        let status = StatusLine {
            label: "Saved",
            level: StatusLevel::Healthy,
            context: "All applied",
            metadata: "",
        };
        for (width, unsaved, expect_save, expect_shortcuts_row) in
            [(960.0, 2, true, true), (560.0, 0, false, false)]
        {
            let ctx = Context::default();
            let mut state = SettingsShellState {
                active_category: 1,
                ..Default::default()
            };
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
                    ..Default::default()
                },
                |ui| {
                    let _ = settings_shell(
                        ui,
                        Id::unique("settings"),
                        &mut state,
                        &cats,
                        unsaved,
                        status,
                        |ui| {
                            ui.label("Rows");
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
            assert_eq!(texts.iter().any(|t| t == "Save"), expect_save);
            assert_eq!(texts.iter().any(|t| t == "Shortcuts"), expect_shortcuts_row);
        }
    }
}

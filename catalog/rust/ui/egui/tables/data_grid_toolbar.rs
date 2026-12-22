//! Single compact table toolbar unifying search, filter count, density and actions.

use crate::{
    theme_tokens::{ThemeTokens, UiDensity},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
};
use eframe::egui::{
    Button, CornerRadius, Frame, Id, Margin, RichText, Role, Stroke, TextEdit, Ui, WidgetInfo,
};

/// Interaction emitted by [`data_grid_toolbar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridToolbarEvent {
    /// Query text changed.
    QueryChanged,
    /// User toggled table density between Compact and Comfortable.
    DensityChanged(UiDensity),
    /// User requested opening the column picker.
    ToggleColumns,
    /// User clicked the primary toolbar action.
    PrimaryAction,
    /// User cleared active filters.
    ClearFilters,
}

/// Renders a wrapping, theme-consistent toolbar sized from [`ThemeTokens`]
/// with deterministic ID scoping and accessible filter-clear controls.
pub fn data_grid_toolbar(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    query: &mut String,
    active_filters: usize,
    density: &mut UiDensity,
    primary_label: Option<&str>,
) -> Option<GridToolbarEvent> {
    let palette = WorkbenchPalette::for_theme(theme);
    let tokens = ThemeTokens::for_density(*density);
    let mut event = None;

    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = tokens.gap_x;
            let search_width = (ui.available_width() * 0.42).clamp(110.0, 260.0);
            let input = ui.add_sized(
                [search_width, tokens.control_height],
                TextEdit::singleline(query).hint_text("Search…"),
            );
            if input.changed() {
                event = Some(GridToolbarEvent::QueryChanged);
            }
            if active_filters > 0 {
                Frame::new()
                    .fill(palette.selected)
                    .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(
                                RichText::new(format!("{active_filters} active"))
                                    .size(11.5)
                                    .color(palette.accent),
                            );
                            let clear_resp = ui
                                .add(
                                    Button::new(
                                        RichText::new("×").size(12.0).color(palette.accent),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("Clear filters");
                            clear_resp.widget_info(|| {
                                WidgetInfo::labeled(Role::Button, true, "Clear filters")
                            });
                            if clear_resp.clicked() {
                                event = Some(GridToolbarEvent::ClearFilters);
                            }
                        });
                    });
            }

            let density_label = match density {
                UiDensity::Compact => "Compact",
                UiDensity::Comfortable => "Comfortable",
            };
            if ui
                .add(
                    Button::new(RichText::new(density_label).size(12.5).color(palette.muted))
                        .fill(palette.surface)
                        .stroke(Stroke::new(1.0, palette.border))
                        .min_size(eframe::egui::vec2(0.0, tokens.control_height)),
                )
                .clicked()
            {
                *density = match *density {
                    UiDensity::Compact => UiDensity::Comfortable,
                    UiDensity::Comfortable => UiDensity::Compact,
                };
                event = Some(GridToolbarEvent::DensityChanged(*density));
            }
            if ui
                .add(
                    Button::new(RichText::new("Columns").size(12.5).color(palette.muted))
                        .fill(palette.surface)
                        .stroke(Stroke::new(1.0, palette.border))
                        .min_size(eframe::egui::vec2(0.0, tokens.control_height)),
                )
                .clicked()
            {
                event = Some(GridToolbarEvent::ToggleColumns);
            }
            if let Some(label) = primary_label
                && ui
                    .add(
                        Button::new(RichText::new(label).color(palette.text).size(12.5))
                            .fill(palette.selected)
                            .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.6)))
                            .min_size(eframe::egui::vec2(0.0, tokens.control_height)),
                    )
                    .clicked()
            {
                event = Some(GridToolbarEvent::PrimaryAction);
            }
        });
    });

    event
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape, vec2};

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
    fn emits_clear_density_and_query_events_and_hides_optional_elements() {
        let ctx = Context::default();
        let mut query = String::new();
        let mut density = UiDensity::Comfortable;
        let step = |query: &mut String, density: &mut UiDensity, events, filters, primary| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 120.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = data_grid_toolbar(
                        ui,
                        Id::unique("grid_tb"),
                        WorkbenchTheme::Light,
                        query,
                        filters,
                        density,
                        primary,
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

        let (_, texts) = step(&mut query, &mut density, vec![], 0, None);
        assert!(!texts.iter().any(|t| t.contains("active")));
        assert!(!texts.iter().any(|t| t == "New"));

        // Focus search input and type text.
        let _ = step(
            &mut query,
            &mut density,
            vec![key_press(Key::Tab)],
            2,
            Some("New"),
        );
        let (q_evt, active_texts) = step(
            &mut query,
            &mut density,
            vec![Event::Text(String::from("ab"))],
            2,
            Some("New"),
        );
        assert_eq!(q_evt, Some(GridToolbarEvent::QueryChanged));
        assert_eq!(query, "ab");
        assert!(active_texts.iter().any(|t| t == "2 active"));

        // Tab to clear (×) button and activate with Enter.
        let _ = step(
            &mut query,
            &mut density,
            vec![key_press(Key::Tab)],
            2,
            Some("New"),
        );
        let (clear_evt, _) = step(
            &mut query,
            &mut density,
            vec![key_press(Key::Enter)],
            2,
            Some("New"),
        );
        assert_eq!(clear_evt, Some(GridToolbarEvent::ClearFilters));

        // Tab to density button and toggle Comfortable -> Compact.
        let _ = step(
            &mut query,
            &mut density,
            vec![key_press(Key::Tab)],
            2,
            Some("New"),
        );
        let (density_evt, _) = step(
            &mut query,
            &mut density,
            vec![key_press(Key::Enter)],
            2,
            Some("New"),
        );
        assert_eq!(
            density_evt,
            Some(GridToolbarEvent::DensityChanged(UiDensity::Compact))
        );
        assert_eq!(density, UiDensity::Compact);
    }
}

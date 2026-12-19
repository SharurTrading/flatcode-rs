//! Responsive before/after source inspection.
use crate::{
    pane_switcher::{PaneChoice, pane_switcher},
    source_listing::source_listing,
};
use eframe::egui::{Id, RichText, Ui};
/// Visible source version at narrow widths.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonPane {
    /// Original document.
    Before,
    /// Proposed document.
    #[default]
    After,
}
/// Renders both source versions at wide widths, one selected version otherwise.
pub fn source_comparison(
    ui: &mut Ui,
    id: Id,
    before: &str,
    after: &str,
    pane: &mut ComparisonPane,
) {
    if ui.available_width() >= 720.0 {
        ui.columns(2, |columns| {
            for (column, (title, source)) in columns
                .iter_mut()
                .zip([("Before", before), ("After", after)])
            {
                column.label(RichText::new(title).strong());
                source_listing(column, id.with(title), source, None);
            }
        });
    } else {
        let mut selected = Some(match pane {
            ComparisonPane::Before => 0,
            ComparisonPane::After => 1,
        });
        pane_switcher(
            ui,
            &[
                PaneChoice {
                    id: 0,
                    label: "Before",
                    enabled: true,
                },
                PaneChoice {
                    id: 1,
                    label: "After",
                    enabled: true,
                },
            ],
            &mut selected,
        );
        *pane = if selected == Some(0) {
            ComparisonPane::Before
        } else {
            ComparisonPane::After
        };
        let (title, source) = match pane {
            ComparisonPane::Before => ("Before", before),
            ComparisonPane::After => ("After", after),
        };
        source_listing(ui, id.with(title), source, None);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};
    #[test]
    fn wide_comparison_shows_both_versions_and_narrow_respects_selection() {
        let context = Context::default();
        let mut pane = ComparisonPane::After;
        for (width, expect_old) in [(900.0, true), (400.0, false)] {
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 280.0))),
                    ..Default::default()
                },
                |ui| {
                    source_comparison(
                        ui,
                        Id::unique("comparison"),
                        "original",
                        "proposed",
                        &mut pane,
                    );
                },
            );
            output.textures_delta.clear();
            let rendered = |label| {
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            };
            assert_eq!(rendered("original"), expect_old);
            assert!(rendered("proposed"));
        }
    }
}

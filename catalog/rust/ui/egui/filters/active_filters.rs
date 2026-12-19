//! Compact individual and aggregate filter removal requests.
use eframe::egui::{Button, RichText, Ui};
/// One active filter description.
#[derive(Clone, Copy, Debug)]
pub struct ActiveFilter<'a> {
    /// Stable filter identity.
    pub id: u64,
    /// Human-readable value.
    pub label: &'a str,
}
/// Host request to modify active filters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterRemoval {
    /// No change.
    #[default]
    None,
    /// Remove one filter.
    One(u64),
    /// Remove all visible active filters.
    All,
}
/// Presents active filters and returns one removal request.
pub fn active_filters(ui: &mut Ui, filters: &[ActiveFilter<'_>]) -> FilterRemoval {
    let mut event = FilterRemoval::None;
    ui.horizontal_wrapped(|ui| {
        for filter in filters {
            if ui
                .push_id(filter.id, |ui| {
                    ui.add(Button::new(format!("{} ×", filter.label)))
                        .on_hover_text("Remove filter")
                })
                .inner
                .clicked()
            {
                event = FilterRemoval::One(filter.id);
            }
        }
        if !filters.is_empty()
            && ui
                .add(Button::new(RichText::new("Clear all").weak()).frame(false))
                .clicked()
        {
            event = FilterRemoval::All;
        }
    });
    event
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn clear_all_is_visible_only_when_filters_are_active() {
        let context = Context::default();
        let active = [ActiveFilter {
            id: 1,
            label: "Draft",
        }];
        for filters in [&active[..], &[][..]] {
            let mut output = context.run_ui(RawInput::default(), |ui| {
                assert_eq!(active_filters(ui, filters), FilterRemoval::None);
            });
            output.textures_delta.clear();
            assert_eq!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Clear all")),
                !filters.is_empty()
            );
        }
    }
}

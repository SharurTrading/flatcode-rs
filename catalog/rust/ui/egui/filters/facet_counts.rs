//! Faceted filters which leave selected zero-count choices removable.
use eframe::egui::{Checkbox, Ui};
use std::collections::BTreeSet;
/// Facet value and current matching count.
#[derive(Clone, Copy, Debug)]
pub struct FacetCount<'a> {
    /// Stable unique facet identity.
    pub id: u64,
    /// Facet label.
    pub label: &'a str,
    /// Count for current search context.
    pub count: usize,
}
/// Reconciles selection with supplied facets and renders choices.
///
/// Unselected zero-count choices are disabled. Selected choices remain removable.
pub fn facet_counts(ui: &mut Ui, facets: &[FacetCount<'_>], selected: &mut BTreeSet<u64>) {
    let valid: BTreeSet<_> = facets.iter().map(|facet| facet.id).collect();
    selected.retain(|id| valid.contains(id));
    for facet in facets {
        let mut checked = selected.contains(&facet.id);
        let enabled = checked || facet.count > 0;
        let label = facet.label;
        let count = facet.count;
        if ui
            .push_id(facet.id, |ui| {
                ui.add_enabled(
                    enabled,
                    Checkbox::new(&mut checked, format!("{label} ({count})")),
                )
            })
            .inner
            .changed()
        {
            if checked {
                selected.insert(facet.id);
            } else {
                selected.remove(&facet.id);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn selected_zero_count_facet_survives_and_removed_facet_is_cleared() {
        let facets = [
            FacetCount {
                id: 1,
                label: "Draft",
                count: 0,
            },
            FacetCount {
                id: 2,
                label: "Published",
                count: 12,
            },
        ];
        let mut selected = BTreeSet::from([1, 3]);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            facet_counts(ui, &facets, &mut selected);
        });
        output.textures_delta.clear();
        assert_eq!(selected, BTreeSet::from([1]));
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Draft (0)"))
        );
    }
}

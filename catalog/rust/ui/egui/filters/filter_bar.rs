//! A search and single-selection filter header composed from reusable controls.

use eframe::egui::{Frame, Id, Ui};

use crate::filter_tabs::filter_tabs;
use crate::search_field::{SearchFieldResponse, search_field};

/// Caller-owned filter values. The default is an empty query with no selection.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FilterState {
    /// The current search text.
    pub query: String,
    /// The selected label index, or `None` for no selection.
    pub selected: Option<usize>,
}

/// Responses from the search and filter controls.
pub struct FilterBarResponse {
    /// Search edit and clear button responses.
    pub search: SearchFieldResponse,
    /// Whether the selection changed, including normalization of an invalid index.
    pub selection_changed: bool,
}

impl FilterBarResponse {
    /// Whether either filter value changed during the current frame.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.search.edit.changed() || self.selection_changed
    }
}

/// Shows a theme-aware search header with tabs that wrap on narrow layouts.
///
/// For example, a catalog can supply the search label "Find products" and tabs
/// "All", "In stock" and "Archived". The caller interprets both filter values.
/// Use a stable, unique `id` for each bar and keep the label order stable. An
/// invalid selection is reset to `None`. Clear and tab actions support keyboard input.
pub fn filter_bar(
    ui: &mut Ui,
    id: Id,
    search_label: &str,
    labels: &[&str],
    state: &mut FilterState,
) -> FilterBarResponse {
    ui.push_id(id, |ui| {
        Frame::new()
            .fill(ui.visuals().faint_bg_color)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(8)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    let search = search_field(ui, id.with("query"), search_label, &mut state.query);
                    if !labels.is_empty() {
                        ui.add_space(4.0);
                    }
                    let selection_changed = filter_tabs(ui, labels, &mut state.selected);
                    FilterBarResponse {
                        search,
                        selection_changed,
                    }
                })
                .inner
            })
            .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2, Visuals};

    fn frame(
        context: &Context,
        state: &mut FilterState,
        labels: &[&str],
        events: Vec<Event>,
    ) -> FilterBarResponse {
        let mut response = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(180.0, 320.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = Some(filter_bar(
                    ui,
                    Id::unique("catalog"),
                    "Find products",
                    labels,
                    state,
                ));
            },
        );
        output.textures_delta.clear();
        response.expect("filter bar rendered")
    }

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
    fn query_edits_and_tab_selection_report_changes_independently() {
        for visuals in [Visuals::light(), Visuals::dark()] {
            let context = Context::default();
            context.set_visuals(visuals);
            let mut state = FilterState {
                query: String::new(),
                selected: Some(usize::MAX),
            };
            let labels = ["All products", "In stock", "Archived products"];
            let response = frame(&context, &mut state, &labels, Vec::new());
            assert!(response.changed());
            assert!(response.selection_changed);
            assert_eq!(state.selected, None);
            assert!(response.search.edit.rect.right() <= 180.0);
            assert!(response.search.clear.rect.right() <= 180.0);
            assert!(!response.search.clear.enabled());

            response.search.edit.request_focus();
            let response = frame(
                &context,
                &mut state,
                &labels,
                vec![Event::Text("Tea".into())],
            );
            assert!(response.changed());
            assert!(!response.selection_changed);
            assert_eq!(state.query, "Tea");
            assert_eq!(state.selected, None);

            assert!(!frame(&context, &mut state, &labels, Vec::new()).changed());
            assert!(!frame(&context, &mut state, &labels, vec![key_press(Key::Tab)]).changed());
            let response = frame(&context, &mut state, &labels, vec![key_press(Key::Enter)]);
            assert!(response.selection_changed);
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.query, "Tea");

            response.search.clear.request_focus();
            let response = frame(&context, &mut state, &labels, vec![key_press(Key::Enter)]);
            assert!(response.changed());
            assert!(!response.selection_changed);
            assert!(response.search.edit.has_focus());
            assert_eq!(state.query, "");
            assert_eq!(state.selected, Some(0));

            assert!(frame(&context, &mut state, &[], Vec::new()).changed());
            assert_eq!(state.selected, None);
            assert!(!frame(&context, &mut state, &[], Vec::new()).changed());
        }
    }
}

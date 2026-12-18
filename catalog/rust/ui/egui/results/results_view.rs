//! A reusable filtered and paginated results view composed from smaller widgets.

use std::num::NonZeroUsize;

use eframe::egui::{Id, Ui};

use crate::empty_state::empty_state;
use crate::filter_bar::{FilterBarResponse, FilterState, filter_bar};
use crate::page_controls::{PageControlsResponse, page_controls};

/// Caller-owned view state. Changing filters or the page size returns to the first page.
pub struct ResultsState {
    filters: FilterState,
    page_index: usize,
    page_size: NonZeroUsize,
}

impl ResultsState {
    /// Starts with empty filters and the first page at the supplied positive size.
    #[must_use]
    pub fn new(page_size: NonZeroUsize) -> Self {
        Self {
            filters: FilterState::default(),
            page_index: 0,
            page_size,
        }
    }

    /// Current query and tab selection.
    #[must_use]
    pub const fn filters(&self) -> &FilterState {
        &self.filters
    }

    /// Replaces the filters, resetting the page only when a filter value changes.
    pub fn set_filters(&mut self, filters: FilterState) {
        if self.filters != filters {
            self.filters = filters;
            self.page_index = 0;
        }
    }

    /// The zero-based page index.
    #[must_use]
    pub const fn page_index(&self) -> usize {
        self.page_index
    }

    /// Requests a page. The view clamps this index against the latest result count.
    pub const fn set_page_index(&mut self, page_index: usize) {
        self.page_index = page_index;
    }

    /// The maximum number of rows rendered per page.
    #[must_use]
    pub const fn page_size(&self) -> NonZeroUsize {
        self.page_size
    }

    /// Changes the page size, returning to the first page if the size changed.
    pub fn set_page_size(&mut self, page_size: NonZeroUsize) {
        if self.page_size != page_size {
            self.page_size = page_size;
            self.page_index = 0;
        }
    }
}

/// Results and child responses after applying this frame's input.
pub struct ResultsViewResponse {
    /// The search and filter header responses.
    pub filters: FilterBarResponse,
    /// The navigation responses and visible range within the filtered sequence.
    pub pages: PageControlsResponse,
    /// Total matching items across all pages.
    pub matched_count: usize,
}

/// Renders the current filtered page, or a descriptive empty state.
///
/// For example, for a product list the predicate can compare the query against
/// product names and interpret the selected tab as a stock category. The row
/// renderer can display the product name, price and a caller-handled action.
/// The predicate is evaluated once per item in input order each invocation, with
/// matching references collected for pagination. The row renderer is called in
/// that order for only the visible matches. Use stable
/// item identities for interactive row widgets and a unique, persistent `id`
/// for the view. Keep label order stable or update the corresponding selection.
/// Filter changes reset pagination, and data changes clamp the current page.
pub fn results_view<T>(
    ui: &mut Ui,
    id: Id,
    items: &[T],
    labels: &[&str],
    state: &mut ResultsState,
    mut matches: impl FnMut(&T, &FilterState) -> bool,
    mut render_item: impl FnMut(&mut Ui, &T),
) -> ResultsViewResponse {
    ui.push_id(id, |ui| {
        ui.vertical(|ui| {
            let filters = filter_bar(ui, id.with("filters"), "Search", labels, &mut state.filters);
            if filters.changed() {
                state.page_index = 0;
            }
            let filtered: Vec<_> = items
                .iter()
                .filter(|item| matches(item, &state.filters))
                .collect();
            ui.add_space(4.0);
            let pages = page_controls(ui, filtered.len(), state.page_size, &mut state.page_index);
            ui.add_space(4.0);
            if filtered.is_empty() {
                if items.is_empty() {
                    empty_state(ui, "No items", "There are no items to display.", None);
                } else {
                    empty_state(
                        ui,
                        "No matching results",
                        "Try a shorter search or another filter.",
                        None,
                    );
                }
            } else {
                for item in &filtered[pages.range.clone()] {
                    render_item(ui, item);
                }
            }
            ResultsViewResponse {
                filters,
                pages,
                matched_count: filtered.len(),
            }
        })
        .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2};

    fn frame(
        context: &Context,
        items: &[&'static str],
        labels: &[&str],
        state: &mut ResultsState,
        events: Vec<Event>,
    ) -> (ResultsViewResponse, Vec<&'static str>) {
        let mut response = None;
        let mut rendered = Vec::new();
        let mut examined = Vec::new();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 480.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = Some(results_view(
                    ui,
                    Id::unique("results"),
                    items,
                    labels,
                    state,
                    |item, filters| {
                        examined.push(*item);
                        item.contains(&filters.query)
                            && (filters.selected != Some(0) || item.starts_with('A'))
                            && (filters.selected != Some(1) || item.starts_with('B'))
                    },
                    |ui, item| {
                        rendered.push(*item);
                        ui.label(*item);
                    },
                ));
            },
        );
        output.textures_delta.clear();
        assert_eq!(examined, items);
        (response.expect("results rendered"), rendered)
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
    fn renders_only_requested_page_in_input_order() {
        let context = Context::default();
        let items = ["Alpha", "Beta", "Alpine", "Banana", "Atlas", "Bramble"];
        let labels = ["A entries", "B entries"];
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        state.set_page_index(2);
        let (response, rendered) = frame(&context, &items, &labels, &mut state, Vec::new());
        assert_eq!(rendered, ["Atlas", "Bramble"]);
        assert_eq!(response.pages.range, 4..6);
        assert_eq!(response.matched_count, items.len());
    }

    #[test]
    fn typing_and_clearing_query_resets_page_and_filters_results() {
        let context = Context::default();
        let items = ["Alpha", "Beta", "Alpine", "Banana", "Atlas", "Bramble"];
        let labels = ["A entries", "B entries"];
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        state.set_page_index(2);
        let (response, _) = frame(&context, &items, &labels, &mut state, Vec::new());

        response.filters.search.edit.request_focus();
        let (response, rendered) = frame(
            &context,
            &items,
            &labels,
            &mut state,
            vec![Event::Text("a".into())],
        );
        assert_eq!(state.page_index(), 0);
        assert_eq!(state.filters().query, "a");
        assert_eq!(response.matched_count, 5);
        assert_eq!(rendered, ["Alpha", "Beta"]);
        assert!(response.pages.next.enabled());

        state.set_page_index(2);
        let (response, _) = frame(&context, &items, &labels, &mut state, Vec::new());
        response.filters.search.clear.request_focus();
        let (response, rendered) = frame(
            &context,
            &items,
            &labels,
            &mut state,
            vec![key_press(Key::Enter)],
        );
        assert_eq!(state.filters().query, "");
        assert_eq!(state.page_index(), 0);
        assert_eq!(response.matched_count, items.len());
        assert_eq!(rendered, ["Alpha", "Beta"]);
    }

    #[test]
    fn tab_selection_and_removal_reset_page_while_next_advances_results() {
        let context = Context::default();
        let items = ["Alpha", "Beta", "Alpine", "Banana", "Atlas", "Bramble"];
        let labels = ["A entries", "B entries"];
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        let (response, _) = frame(&context, &items, &labels, &mut state, Vec::new());
        response.filters.search.edit.request_focus();

        state.set_page_index(2);
        frame(
            &context,
            &items,
            &labels,
            &mut state,
            vec![key_press(Key::Tab)],
        );
        let (response, rendered) = frame(
            &context,
            &items,
            &labels,
            &mut state,
            vec![key_press(Key::Enter)],
        );
        assert!(response.filters.selection_changed);
        assert_eq!(state.filters().selected, Some(0));
        assert_eq!(state.page_index(), 0);
        assert_eq!(response.matched_count, 3);
        assert_eq!(rendered, ["Alpha", "Alpine"]);

        response.pages.next.request_focus();
        let (response, rendered) = frame(
            &context,
            &items,
            &labels,
            &mut state,
            vec![key_press(Key::Enter)],
        );
        assert_eq!(state.page_index(), 1);
        assert_eq!(response.pages.range, 2..3);
        assert_eq!(rendered, ["Atlas"]);
        let (response, _) = frame(&context, &items, &labels, &mut state, Vec::new());
        assert!(!response.pages.next.enabled());
        let (response, rendered) = frame(&context, &items, &[], &mut state, Vec::new());
        assert_eq!(state.page_index(), 0);
        assert_eq!(state.filters().selected, None);
        assert_eq!(response.matched_count, items.len());
        assert_eq!(rendered, ["Alpha", "Beta"]);
    }

    #[test]
    fn query_with_no_matches_resets_page_and_renders_no_rows() {
        let context = Context::default();
        let items = ["Alpha", "Beta", "Alpine", "Banana", "Atlas", "Bramble"];
        let labels = ["A entries", "B entries"];
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        state.set_page_index(usize::MAX);
        state.set_filters(FilterState {
            query: String::from("missing"),
            selected: None,
        });
        assert_eq!(state.page_index(), 0);
        let (response, rendered) = frame(&context, &items, &labels, &mut state, Vec::new());
        assert_eq!(response.matched_count, 0);
        assert!(response.pages.range.is_empty());
        assert_eq!(rendered, [] as [&str; 0]);
    }

    #[test]
    fn empty_input_clamps_page_and_renders_no_rows() {
        let context = Context::default();
        let labels = ["A entries", "B entries"];
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        state.set_page_index(usize::MAX);
        let (response, rendered) = frame(&context, &[], &labels, &mut state, Vec::new());
        assert_eq!(state.page_index(), 0);
        assert_eq!(response.matched_count, 0);
        assert_eq!(rendered, [] as [&str; 0]);
    }

    #[test]
    fn only_changed_page_size_resets_page() {
        let size = NonZeroUsize::new(2).expect("two results per page");
        let mut state = ResultsState::new(size);
        state.set_page_index(2);
        state.set_page_size(size);
        assert_eq!(state.page_index(), 2);
        state.set_page_size(NonZeroUsize::MIN);
        assert_eq!(state.page_index(), 0);
        assert_eq!(state.page_size(), NonZeroUsize::MIN);
    }
}

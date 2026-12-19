//! Searchable records with a responsive list and inspector.

use std::{cell::Cell, num::NonZeroUsize};

use eframe::egui::{Atom, Button, Id, ScrollArea, Ui, vec2};

pub use crate::record_index::RecordIndex;
use crate::{
    empty_state::empty_state,
    inspector_panel::inspector_panel,
    page_controls::page_controls,
    record_split_view::{RecordPane, record_split_view},
    search_field::search_field,
};

/// Keep one browser per view. The caller owns the records and renders their details.
pub struct RecordBrowser {
    query: String,
    page: usize,
    size: NonZeroUsize,
    selected: Option<u64>,
}

impl RecordBrowser {
    /// Starts on the first page with no active filter or selection.
    #[must_use]
    pub fn new(page_size: NonZeroUsize) -> Self {
        Self {
            query: String::new(),
            page: 0,
            size: page_size,
            selected: None,
        }
    }

    /// ID selected on the most recently displayed page.
    #[must_use]
    pub const fn selected(&self) -> Option<u64> {
        self.selected
    }

    /// Shows a ranked page and returns the inspector's output when rendered.
    ///
    /// Use a stable, unique view ID. Editing the query starts over. A selection that
    /// leaves the page is cleared. On narrow layouts close the inspector to return
    /// to the list. The in-memory search runs on each frame on the UI thread.
    pub fn show<T, R>(
        &mut self,
        ui: &mut Ui,
        id: Id,
        records: &RecordIndex<T>,
        search_label: &str,
        title: impl Fn(&T) -> &str,
        details: impl FnOnce(&mut Ui, u64, &T) -> R,
    ) -> Option<R> {
        ui.push_id(id, |ui| {
            let field = search_field(ui, id.with("query"), search_label, &mut self.query);
            if field.edit.changed() {
                self.page = 0;
                self.selected = None;
            }
            let (total, mut rows) = records.page(&self.query, self.page, self.size);
            let previous = self.page;
            page_controls(ui, total, self.size, &mut self.page);
            if self.page != previous {
                rows = records.page(&self.query, self.page, self.size).1;
            }
            self.selected = self.selected.filter(|key| rows.contains(key));
            ui.add_space(6.0);
            if rows.is_empty() {
                if self.query.trim().is_empty() {
                    empty_state(ui, "No records", "There is nothing to browse yet.", None);
                } else {
                    empty_state(
                        ui,
                        "No matches",
                        "Try another word or clear the search.",
                        None,
                    );
                }
                return None;
            }
            let active = if self.selected.is_some() {
                RecordPane::Detail
            } else {
                RecordPane::List
            };
            // The list can change the inspector selection in the same frame.
            let selected = Cell::new(self.selected);
            let panes = record_split_view(
                ui,
                id,
                active,
                |ui| {
                    ScrollArea::vertical().id_salt("rows").show(ui, |ui| {
                        for key in rows {
                            if let Some(item) = records.get(key) {
                                ui.push_id(key, |ui| {
                                    let button = Button::selectable(
                                        selected.get() == Some(key),
                                        (title(item), Atom::grow()),
                                    )
                                    .min_size(vec2(ui.available_width(), 34.0))
                                    .truncate();
                                    if ui.add(button).clicked() {
                                        selected.set(Some(key));
                                    }
                                });
                            }
                        }
                    });
                },
                |ui| {
                    let Some(key) = selected.get() else {
                        empty_state(
                            ui,
                            "Select a record",
                            "Choose a result to see its details.",
                            None,
                        );
                        return None;
                    };
                    let item = records.get(key)?;
                    let response = ui
                        .push_id(("detail", key), |ui| {
                            inspector_panel(ui, title(item), |ui| details(ui, key, item))
                        })
                        .inner;
                    if response.close {
                        selected.set(None);
                    }
                    Some(response.content)
                },
            );
            if self.selected != selected.get() {
                self.selected = selected.get();
                ui.ctx().request_repaint();
            }
            panes.detail.flatten()
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Pos2, RawInput, Rect};

    fn frame(
        context: &Context,
        records: &RecordIndex<String>,
        browser: &mut RecordBrowser,
        width: f32,
        events: Vec<Event>,
    ) -> Option<(u64, String)> {
        let mut detail = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 480.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                detail = browser.show(
                    ui,
                    Id::unique("orders"),
                    records,
                    "Search orders",
                    String::as_str,
                    |_, key, item| (key, item.clone()),
                );
            },
        );
        output.textures_delta.clear();
        detail
    }

    fn parcels() -> RecordIndex<String> {
        let mut records = RecordIndex::default();
        records.replace(1, "Parcel".to_owned(), "red");
        records.replace(2, "Parcel".to_owned(), "blue");
        records
    }

    #[test]
    fn empty_index_has_no_details() {
        let context = Context::default();
        let records = RecordIndex::default();
        let mut browser = RecordBrowser::new(NonZeroUsize::MIN);

        assert_eq!(frame(&context, &records, &mut browser, 940.0, vec![]), None);
    }

    #[test]
    fn selected_parcel_has_details_at_both_layout_widths() {
        let context = Context::default();
        let records = parcels();
        let mut browser = RecordBrowser::new(NonZeroUsize::MIN);
        browser.page = 1;
        browser.selected = Some(2);

        for width in [940.0, 420.0] {
            assert_eq!(
                frame(&context, &records, &mut browser, width, vec![]),
                Some((2, "Parcel".to_owned()))
            );
        }
    }

    #[test]
    fn typing_query_resets_page_and_clears_selection() {
        let context = Context::default();
        let records = parcels();
        let mut browser = RecordBrowser::new(NonZeroUsize::MIN);
        browser.page = 1;
        browser.selected = Some(2);
        frame(&context, &records, &mut browser, 420.0, vec![]);
        context.memory_mut(|memory| memory.request_focus(Id::unique("orders").with("query")));

        let typed = vec![Event::Text("red".into())];
        assert_eq!(frame(&context, &records, &mut browser, 420.0, typed), None);
        assert_eq!(browser.query, "red");
        assert_eq!(browser.page, 0);
        assert_eq!(browser.selected(), None);
    }

    #[test]
    fn replacing_parcel_with_nonmatching_record_clears_selection() {
        let context = Context::default();
        let mut records = parcels();
        let mut browser = RecordBrowser::new(NonZeroUsize::MIN);
        browser.query = "red".to_owned();
        browser.selected = Some(1);
        records.replace(1, "Parcel".to_owned(), "green");

        assert_eq!(frame(&context, &records, &mut browser, 940.0, vec![]), None);
        assert_eq!(browser.selected(), None);
    }

    #[test]
    fn removing_selected_parcel_clamps_page_and_clears_selection() {
        let context = Context::default();
        let mut records = parcels();
        let mut browser = RecordBrowser::new(NonZeroUsize::MIN);
        browser.page = 1;
        browser.selected = Some(2);
        records.remove(2);

        assert_eq!(frame(&context, &records, &mut browser, 420.0, vec![]), None);
        assert_eq!(browser.page, 0);
        assert_eq!(browser.selected(), None);
    }
}

//! A virtualized selectable native table for large caller-owned record lists.

use eframe::egui::{Button, Id, Label, RichText, ScrollArea, Ui, WidgetText, vec2};
use std::ops::Range;

use crate::table_columns::TableColumn;
use crate::table_selection::{SelectionGesture, TableSelection};
use crate::table_sort::{TableSort, table_sort_header};

/// Borrowed table data. Use stable unique record and column identities.
pub struct VirtualTableView<'a> {
    /// Record identities in current caller-defined order.
    pub rows: &'a [u64],
    /// Visible columns in display order.
    pub columns: &'a [TableColumn<'a>],
}

/// Interaction and virtualization information for the current frame.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct VirtualTableResponse {
    /// Logical visible range of record indices requested from the renderer.
    pub visible: Range<usize>,
    /// Most recently activated record, if any.
    pub activated: Option<u64>,
    /// Whether the sort header changed its request.
    pub sort_changed: bool,
}

/// Displays scrollable columns and only renders rows inside the viewport.
///
/// The cell callback is invoked once per visible cell per egui pass. It should
/// be inexpensive and return plain display text for the supplied IDs. The host
/// applies sort requests and owns selection. Shift selects a range and the
/// platform command modifier toggles individual rows.
pub fn virtual_table<T: Into<WidgetText>>(
    ui: &mut Ui,
    id: Id,
    view: &VirtualTableView<'_>,
    sort: &mut Option<TableSort>,
    selection: &mut TableSelection,
    mut cell: impl FnMut(u64, u64) -> T,
) -> VirtualTableResponse {
    let mut response = VirtualTableResponse::default();
    let available_height = ui.available_height();
    let body_height = if available_height.is_finite() {
        available_height
    } else {
        480.0
    };
    if view.columns.is_empty() {
        ui.label("No visible columns");
        return response;
    }
    ScrollArea::horizontal()
        .id_salt(id.with("horizontal"))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            ui.horizontal(|ui| {
                for column in view.columns {
                    ui.push_id(column.id, |ui| {
                        let width = f32::from(column.width.get());
                        if column.sortable {
                            response.sort_changed |=
                                table_sort_header(ui, column.id, column.label, width, sort);
                        } else {
                            ui.add_sized(
                                vec2(width, 30.0),
                                Label::new(RichText::new(column.label).strong()).truncate(),
                            );
                        }
                    });
                }
            });
            ui.separator();
            if view.rows.is_empty() {
                ui.label(RichText::new("No records").weak());
            }
            ScrollArea::vertical()
                .id_salt(id.with("rows"))
                .max_height(body_height)
                .auto_shrink([false, false])
                .show_rows(ui, 32.0, view.rows.len(), |ui, visible| {
                    for index in visible.clone() {
                        if let Some(&row) = view.rows.get(index) {
                            ui.push_id(row, |ui| {
                                ui.horizontal(|ui| {
                                    for column in view.columns {
                                        ui.push_id(column.id, |ui| {
                                            let selected = selection.selected().contains(&row);
                                            let text: WidgetText = cell(row, column.id).into();
                                            let button =
                                                Button::selectable(selected, text).truncate();
                                            if ui
                                                .add_sized(
                                                    vec2(f32::from(column.width.get()), 32.0),
                                                    button,
                                                )
                                                .clicked()
                                            {
                                                let modifiers = ui.input(|input| input.modifiers);
                                                let gesture = if modifiers.shift {
                                                    SelectionGesture::Range
                                                } else if modifiers.command {
                                                    SelectionGesture::Toggle
                                                } else {
                                                    SelectionGesture::Replace
                                                };
                                                selection.apply(view.rows, row, gesture);
                                                response.activated = Some(row);
                                            }
                                        });
                                    }
                                });
                            });
                        }
                    }
                    response.visible = visible;
                });
        });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape};
    use std::num::NonZeroU16;

    fn columns() -> [TableColumn<'static>; 2] {
        [
            TableColumn {
                id: 8,
                label: "Name",
                width: NonZeroU16::new(140).expect("positive"),
                sortable: true,
            },
            TableColumn {
                id: 9,
                label: "Value",
                width: NonZeroU16::new(180).expect("positive"),
                sortable: false,
            },
        ]
    }

    #[test]
    fn renders_only_visible_cells_and_truncates_long_text() {
        let rows: Vec<u64> = (0..10_000).collect();
        let columns = columns();
        let view = VirtualTableView {
            rows: &rows,
            columns: &columns,
        };
        let mut selection = TableSelection::default();
        let mut sort = None;
        let mut seen = Vec::new();
        let mut visible = 0..0;
        let context = Context::default();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(460.0, 320.0))),
                ..Default::default()
            },
            |ui| {
                let response = virtual_table(
                    ui,
                    Id::unique("records"),
                    &view,
                    &mut sort,
                    &mut selection,
                    |row, column| {
                        seen.push((row, column));
                        if column == 8 {
                            "Long cell contents that cannot fit in the first column"
                        } else {
                            "Value"
                        }
                    },
                );
                visible = response.visible;
            },
        );
        output.textures_delta.clear();
        assert!(visible.len() < rows.len());
        assert_eq!(seen.len(), visible.len().saturating_mul(columns.len()));
        assert!(
            seen.iter()
                .all(|(row, column)| *row < 100 && [8, 9].contains(column))
        );
        let first_column_text = output
            .shapes
            .iter()
            .filter_map(|item| match &item.shape {
                Shape::Text(text) if text.galley.text().starts_with("Long cell") => {
                    Some(text.galley.rect.width())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_ne!(first_column_text, [] as [f32; 0]);
        assert!(first_column_text.iter().all(|width| *width <= 140.0));
    }

    #[test]
    fn keyboard_sorts_column_and_selects_first_row() {
        let rows: Vec<u64> = (0..10_000).collect();
        let columns = columns();
        let view = VirtualTableView {
            rows: &rows,
            columns: &columns,
        };
        let mut selection = TableSelection::default();
        let mut sort = None;
        let context = Context::default();
        context
            .run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(460.0, 320.0))),
                    ..Default::default()
                },
                |ui| {
                    virtual_table(
                        ui,
                        Id::unique("records"),
                        &view,
                        &mut sort,
                        &mut selection,
                        |_, _| "Cell",
                    );
                },
            )
            .textures_delta
            .clear();

        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut activated = None;
        for events in [
            vec![press(Key::Tab)],
            vec![press(Key::Enter)],
            vec![press(Key::Tab)],
            vec![press(Key::Enter)],
        ] {
            context
                .run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(460.0, 320.0))),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        activated = virtual_table(
                            ui,
                            Id::unique("records"),
                            &view,
                            &mut sort,
                            &mut selection,
                            |_, _| "Cell",
                        )
                        .activated;
                    },
                )
                .textures_delta
                .clear();
        }
        assert_eq!(
            sort,
            Some(TableSort {
                column: 8,
                direction: crate::table_sort::SortDirection::Ascending
            })
        );
        assert_eq!(activated, Some(0));
        assert!(selection.selected().contains(&0));
    }
}

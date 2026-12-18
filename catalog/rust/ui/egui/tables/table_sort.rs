//! Sort intent for table headers: ascending, descending or original order.

use eframe::egui::{Button, Ui, vec2};

/// Requested sort direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Smaller values first.
    Ascending,
    /// Larger values first.
    Descending,
}

/// A single-column sort request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSort {
    /// Stable column identifier.
    pub column: u64,
    /// Requested direction.
    pub direction: SortDirection,
}

impl TableSort {
    /// Advances a header through ascending, descending and unsorted states.
    #[must_use]
    pub fn advance(sort: Option<Self>, column: u64) -> Option<Self> {
        match sort {
            Some(current) if current.column == column => match current.direction {
                SortDirection::Ascending => Some(Self {
                    column,
                    direction: SortDirection::Descending,
                }),
                SortDirection::Descending => None,
            },
            _ => Some(Self {
                column,
                direction: SortDirection::Ascending,
            }),
        }
    }
}

/// Shows a sortable header at the supplied width and updates sort intent.
///
/// Pass a positive finite width. Returns whether the request changed. The host owns row ordering.
pub fn table_sort_header(
    ui: &mut Ui,
    column: u64,
    label: &str,
    width: f32,
    sort: &mut Option<TableSort>,
) -> bool {
    let marker = match sort
        .filter(|sort| sort.column == column)
        .map(|sort| sort.direction)
    {
        Some(SortDirection::Ascending) => " ↑",
        Some(SortDirection::Descending) => " ↓",
        None => "",
    };
    if ui
        .add_sized(
            vec2(width, 30.0),
            Button::new(format!("{label}{marker}")).truncate(),
        )
        .clicked()
    {
        *sort = TableSort::advance(*sort, column);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_cycles_sort_direction() {
        let ctx = Context::default();
        let mut sort = None;
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [
            (vec![], None),
            (vec![press(Key::Tab)], None),
            (
                vec![press(Key::Enter)],
                Some(TableSort {
                    column: 1,
                    direction: SortDirection::Ascending,
                }),
            ),
            (
                vec![press(Key::Space)],
                Some(TableSort {
                    column: 1,
                    direction: SortDirection::Descending,
                }),
            ),
            (vec![press(Key::Enter)], None),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    table_sort_header(ui, 1, "Name", 100.0, &mut sort);
                },
            )
            .textures_delta
            .clear();
            assert_eq!(sort, expected);
        }
    }

    #[test]
    fn changing_sort_column_starts_ascending() {
        assert_eq!(
            TableSort::advance(
                Some(TableSort {
                    column: 1,
                    direction: SortDirection::Descending
                }),
                2
            ),
            Some(TableSort {
                column: 2,
                direction: SortDirection::Ascending
            })
        );
    }
}

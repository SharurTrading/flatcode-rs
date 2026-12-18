//! Selection-sensitive toolbar for operating on a set of table records.

use crate::action_toolbar::{ToolbarAction, action_toolbar};
use eframe::egui::{Frame, RichText, Ui};

/// Interaction from the current bulk selection bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BulkActionResponse {
    /// A requested bulk action ID.
    pub action: Option<u64>,
    /// Whether the selection should be cleared.
    pub clear: bool,
}

/// Shows an action bar only when at least one record is selected.
///
/// The host owns selection and handles commands. The bar displays the real
/// selected count and provides a separate clear-selection request.
pub fn bulk_action_bar(
    ui: &mut Ui,
    count: usize,
    actions: &[ToolbarAction<'_>],
) -> BulkActionResponse {
    if count == 0 {
        return BulkActionResponse::default();
    }
    Frame::new()
        .fill(ui.visuals().selection.bg_fill)
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let clear = ui
                .horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{count} selected")).strong());
                    ui.button("Clear selection").clicked()
                })
                .inner;
            let action = action_toolbar(ui, actions);
            BulkActionResponse { action, clear }
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_requests_clear_only_for_nonempty_selection() {
        let ctx = Context::default();
        let mut response = BulkActionResponse::default();
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [
            (vec![], false),
            (vec![press(Key::Tab)], false),
            (vec![press(Key::Enter)], true),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(bulk_action_bar(ui, 0, &[]), BulkActionResponse::default());
                    response = bulk_action_bar(ui, 3, &[]);
                },
            )
            .textures_delta
            .clear();
            assert_eq!(response.clear, expected);
        }
    }
}

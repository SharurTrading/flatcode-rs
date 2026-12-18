//! A master-detail workspace that adapts to the available pane width.

use eframe::egui::{Frame, Id, Margin, Panel, Ui};

/// Active pane when the workspace is too narrow for both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordPane {
    /// Show the list of records.
    #[default]
    List,
    /// Show the selected record details.
    Detail,
}

/// Which slots were rendered and their returned values.
pub struct RecordSplitResponse<L, D> {
    /// Result from the list slot if rendered.
    pub list: Option<L>,
    /// Result from the detail slot if rendered.
    pub detail: Option<D>,
}

/// Shows a resizable list and detail pane on wide layouts.
///
/// On narrow layouts the supplied active pane is the only rendered slot.
/// The host controls active selection and navigation between slots.
pub fn record_split_view<L, D>(
    ui: &mut Ui,
    id: Id,
    active: RecordPane,
    list: impl FnOnce(&mut Ui) -> L,
    detail: impl FnOnce(&mut Ui) -> D,
) -> RecordSplitResponse<L, D> {
    if ui.available_width() >= 760.0 {
        let list = Panel::left(id.with("list"))
            .default_size(300.0)
            .size_range(220.0..=380.0)
            .frame(
                Frame::new()
                    .fill(ui.visuals().faint_bg_color)
                    .inner_margin(Margin::same(10)),
            )
            .show(ui, |ui| {
                ui.take_available_space();
                list(ui)
            })
            .inner;
        RecordSplitResponse {
            list: Some(list),
            detail: Some(detail(ui)),
        }
    } else {
        match active {
            RecordPane::List => RecordSplitResponse {
                list: Some(list(ui)),
                detail: None,
            },
            RecordPane::Detail => RecordSplitResponse {
                list: None,
                detail: Some(detail(ui)),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, vec2};

    #[test]
    fn displays_both_panes_when_wide_and_active_pane_when_narrow() {
        let ctx = Context::default();
        for (width, active, expected) in [
            (900.0, RecordPane::List, (Some(1), Some(2))),
            (440.0, RecordPane::List, (Some(1), None)),
            (440.0, RecordPane::Detail, (None, Some(2))),
        ] {
            ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 400.0))),
                    ..Default::default()
                },
                |ui| {
                    let result = record_split_view(
                        ui,
                        Id::unique("records"),
                        active,
                        |ui| {
                            ui.label("List");
                            1
                        },
                        |ui| {
                            ui.label("Details");
                            2
                        },
                    );
                    assert_eq!((result.list, result.detail), expected);
                },
            )
            .textures_delta
            .clear();
        }
    }
}

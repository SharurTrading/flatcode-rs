//! Resizable workbench tool drawer with an always-present primary content slot.
use eframe::egui::{Frame, Id, Margin, Panel, Ui};
/// Outputs of the rendered content slots.
pub struct DrawerResponse<D, M> {
    /// Drawer output when visible.
    pub drawer: Option<D>,
    /// Main content output.
    pub main: M,
}
/// Renders the drawer beneath the main content when requested.
///
/// The caller controls visibility through its workbench chrome.
pub fn tool_drawer<D, M>(
    ui: &mut Ui,
    id: Id,
    open: bool,
    drawer: impl FnOnce(&mut Ui) -> D,
    main: impl FnOnce(&mut Ui) -> M,
) -> DrawerResponse<D, M> {
    let output = open.then(|| {
        Panel::bottom(id.with("drawer"))
            .default_size(180.0)
            .size_range(90.0..=350.0)
            .resizable(true)
            .frame(
                Frame::new()
                    .fill(ui.visuals().faint_bg_color)
                    .inner_margin(Margin::same(10)),
            )
            .show(ui, |ui| {
                ui.take_available_space();
                drawer(ui)
            })
            .inner
    });
    DrawerResponse {
        drawer: output,
        main: main(ui),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};
    #[test]
    fn drawer_mounting_does_not_remove_primary_content() {
        let context = Context::default();
        for open in [false, true] {
            context
                .run_ui(RawInput::default(), |ui| {
                    let response =
                        tool_drawer(ui, Id::unique("drawer"), open, |_| "logs", |_| "editor");
                    assert_eq!(response.drawer, open.then_some("logs"));
                    assert_eq!(response.main, "editor");
                })
                .textures_delta
                .clear();
        }
    }
}

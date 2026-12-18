//! Expanded navigation with grouped destinations and a contextual content slot.

use eframe::egui::{Align, Label, Layout, RichText, ScrollArea, Ui};

use crate::navigation_list::{NavGroup, navigation_list};

/// Displays the expanded desktop workspace navigation.
///
/// Renders the caller-owned contextual slot after the destination groups.
/// Returns the activated destination; does not change the host's selection.
pub fn navigation_sidebar(
    ui: &mut Ui,
    title: &str,
    groups: &[NavGroup<'_>],
    selected: Option<u64>,
    context: impl FnOnce(&mut Ui),
) -> Option<u64> {
    ui.vertical(|ui| {
        ui.add(Label::new(RichText::new(title).strong().size(14.0)).truncate());
        ui.add_space(8.0);
        ui.separator();
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    let selection = navigation_list(ui, groups, selected);
                    ui.add_space(18.0);
                    context(ui);
                    selection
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
    use eframe::egui::{Context, RawInput, Shape};

    #[test]
    fn renders_context_slot_without_navigation_event() {
        let mut rendered = false;
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(
                navigation_sidebar(ui, "Workspace", &[], None, |ui| {
                    rendered = true;
                    ui.label("Context slot");
                }),
                None
            );
        });
        output.textures_delta.clear();
        assert!(rendered);
        assert!(output.shapes.iter().any(
            |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == "Context slot")
        ));
    }
}

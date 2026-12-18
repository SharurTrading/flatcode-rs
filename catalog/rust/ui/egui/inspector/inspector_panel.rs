//! Scrollable contextual detail inspector with a persistent title and close control.

use eframe::egui::{Align, Label, Layout, RichText, ScrollArea, Ui};

use crate::workbench_icon::{WorkbenchIcon, workbench_icon_button};

/// Response from the inspector container.
pub struct InspectorResponse<R> {
    /// Value returned by the content slot.
    pub content: R,
    /// Whether the user requested closing the inspector.
    pub close: bool,
}

/// Shows the heading, an accessible dismissal action and scrollable content.
pub fn inspector_panel<R>(
    ui: &mut Ui,
    title: &str,
    content: impl FnOnce(&mut Ui) -> R,
) -> InspectorResponse<R> {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.add(Label::new(RichText::new(title).strong()).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close =
                workbench_icon_button(ui, WorkbenchIcon::Close, "Close inspector", false).clicked();
        });
    });
    ui.separator();
    let content = ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, content)
        .inner;
    InspectorResponse { content, close }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn returns_slot_content_and_keyboard_close_request() {
        let ctx = Context::default();
        for (events, expected) in [
            (vec![], false),
            (
                vec![Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                false,
            ),
            (
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                true,
            ),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response = inspector_panel(ui, "Details", |ui| {
                        ui.label("Property");
                        4
                    });
                    assert_eq!(response.content, 4);
                    assert_eq!(response.close, expected);
                },
            )
            .textures_delta
            .clear();
        }
    }
}

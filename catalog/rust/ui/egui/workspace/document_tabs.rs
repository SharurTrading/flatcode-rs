//! Scrollable document tabs with independent activation and close requests.

use eframe::egui::{Button, Id, RichText, ScrollArea, Ui, vec2};

use crate::workbench_icon::{WorkbenchIcon, workbench_icon_button};

/// Presentation of a document tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentTab<'a> {
    /// Stable unique document identity.
    pub id: u64,
    /// Visible title.
    pub label: &'a str,
    /// Whether a close button is present.
    pub closable: bool,
    /// Whether the caller reports unsaved changes.
    pub dirty: bool,
}

/// An explicit request sent by a document tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabEvent {
    /// Activate the identified document.
    Activate(u64),
    /// Request closing the identified document.
    Close(u64),
}

/// Shows the tab strip without mutating the document collection.
///
/// Tabs retain their state across reordering through stable IDs. The full
/// document name and unsaved status remain available in tooltips.
pub fn document_tabs(
    ui: &mut Ui,
    id: Id,
    tabs: &[DocumentTab<'_>],
    active: Option<u64>,
) -> Option<TabEvent> {
    ScrollArea::horizontal()
        .id_salt(id)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let mut event = None;
            ui.horizontal(|ui| {
                for tab in tabs {
                    ui.push_id(tab.id, |ui| {
                        let label = if tab.dirty {
                            format!("{} •", tab.label)
                        } else {
                            tab.label.to_owned()
                        };
                        let button = ui.add(
                            Button::selectable(active == Some(tab.id), RichText::new(label))
                                .min_size(vec2(72.0, 30.0))
                                .truncate(),
                        );
                        let hint = if tab.dirty {
                            format!("{} — unsaved changes", tab.label)
                        } else {
                            tab.label.to_owned()
                        };
                        if button.on_hover_text(hint).clicked() {
                            event = Some(TabEvent::Activate(tab.id));
                        }
                        if tab.closable
                            && workbench_icon_button(
                                ui,
                                WorkbenchIcon::Close,
                                "Close document",
                                false,
                            )
                            .clicked()
                        {
                            event = Some(TabEvent::Close(tab.id));
                        }
                        ui.separator();
                    });
                }
            });
            event
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activates_then_closes_dirty_tab() {
        let tabs = [DocumentTab {
            id: 19,
            label: "Draft",
            closable: true,
            dirty: true,
        }];
        let ctx = Context::default();
        let mut event = None;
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
            (vec![press(Key::Enter)], Some(TabEvent::Activate(19))),
            (vec![press(Key::Tab)], None),
            (vec![press(Key::Space)], Some(TabEvent::Close(19))),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = document_tabs(ui, Id::unique("tabs"), &tabs, None),
            )
            .textures_delta
            .clear();
            assert_eq!(event, expected);
        }
    }
}

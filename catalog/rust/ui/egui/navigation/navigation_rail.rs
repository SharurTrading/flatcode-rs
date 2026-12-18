//! An icon rail for collapsed desktop navigation.

use eframe::egui::{ScrollArea, Ui};

use crate::navigation_list::NavGroup;
use crate::workbench_icon::workbench_icon_button;

/// Shows all destinations in a narrow vertical rail.
///
/// Uses the same caller identifiers and selection as the expanded list.
/// Each destination retains its accessible label and tooltip.
pub fn navigation_rail(ui: &mut Ui, groups: &[NavGroup<'_>], selected: Option<u64>) -> Option<u64> {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut event = None;
            for (index, group) in groups.iter().enumerate() {
                if index != 0 && !group.items.is_empty() {
                    ui.separator();
                }
                for item in group.items {
                    ui.push_id(item.id, |ui| {
                        if workbench_icon_button(
                            ui,
                            item.icon,
                            item.label,
                            selected == Some(item.id),
                        )
                        .clicked()
                        {
                            event = Some(item.id);
                        }
                    });
                }
            }
            event
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation_list::NavItem;
    use crate::workbench_icon::WorkbenchIcon;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activates_focused_icon() {
        let items = [NavItem {
            id: 8,
            label: "Settings",
            detail: "Preferences",
            icon: WorkbenchIcon::Settings,
        }];
        let groups = [NavGroup {
            heading: "More",
            items: &items,
        }];
        let ctx = Context::default();
        let mut event = None;
        for (events, expected) in [
            (vec![], None),
            (
                vec![Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                None,
            ),
            (
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                Some(8),
            ),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = navigation_rail(ui, &groups, None),
            )
            .textures_delta
            .clear();
            assert_eq!(event, expected);
        }
    }
}

//! Desktop navigation entries with stable caller identities.

use eframe::egui::{Atom, Button, IdSalt, RichText, Ui, vec2};

use crate::workbench_icon::{WorkbenchIcon, paint_workbench_icon};

/// A destination in the workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavItem<'a> {
    /// Stable unique destination identifier.
    pub id: u64,
    /// Visible destination name.
    pub label: &'a str,
    /// Supplemental destination description.
    pub detail: &'a str,
    /// Associated visual symbol.
    pub icon: WorkbenchIcon,
}

/// A headed group of destinations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavGroup<'a> {
    /// Heading, or an empty string for an unheaded group.
    pub heading: &'a str,
    /// Destinations in display order.
    pub items: &'a [NavItem<'a>],
}

/// Shows a list of selectable destinations and returns the activated destination.
///
/// Identifiers must remain unique when labels or groups change. The host
/// remains responsible for applying navigation requests.
pub fn navigation_list(ui: &mut Ui, groups: &[NavGroup<'_>], selected: Option<u64>) -> Option<u64> {
    let mut activated = None;
    for group in groups {
        if !group.heading.is_empty() {
            ui.add_space(12.0);
            ui.label(RichText::new(group.heading).weak().size(11.5).strong());
            ui.add_space(2.0);
        }
        for item in group.items {
            ui.push_id(item.id, |ui| {
                // Native button focus and activation remain available for the entire row.
                let icon_id = IdSalt::new("icon");
                let response = Button::selectable(
                    selected == Some(item.id),
                    (
                        Atom::custom(icon_id, vec2(17.0, 17.0)),
                        item.label,
                        Atom::grow(),
                    ),
                )
                .min_size(vec2(ui.available_width(), 34.0))
                .truncate()
                .atom_ui(ui);
                let color = if selected == Some(item.id) {
                    ui.visuals().selection.stroke.color
                } else {
                    ui.visuals().weak_text_color()
                };
                if let Some(rect) = response.rect(icon_id) {
                    paint_workbench_icon(ui, rect, item.icon, color);
                }
                if response.response.on_hover_text(item.detail).clicked() {
                    activated = Some(item.id);
                }
            });
        }
    }
    activated
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activates_each_focused_navigation_item() {
        let items = [
            NavItem {
                id: 42,
                label: "Overview",
                detail: "Project overview",
                icon: WorkbenchIcon::Dashboard,
            },
            NavItem {
                id: 3,
                label: "History",
                detail: "Past sessions",
                icon: WorkbenchIcon::History,
            },
        ];
        let groups = [NavGroup {
            heading: "Workspace",
            items: &items,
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
            (vec![press(Key::Enter)], Some(42)),
            (vec![press(Key::Tab)], None),
            (vec![press(Key::Space)], Some(3)),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = navigation_list(ui, &groups, Some(3)),
            )
            .textures_delta
            .clear();
            assert_eq!(event, expected);
        }
    }
}

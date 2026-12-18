//! Clickable hierarchical context with a passive current location.

use eframe::egui::{Button, RichText, Ui};

/// A prior location that the user may revisit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breadcrumb<'a> {
    /// Stable host location identifier.
    pub id: u64,
    /// Visible location name.
    pub label: &'a str,
}

/// Renders a wrapping hierarchical trail and returns an activated ancestor.
///
/// The current location is text, not a redundant navigation action.
pub fn breadcrumbs(ui: &mut Ui, ancestors: &[Breadcrumb<'_>], current: &str) -> Option<u64> {
    let mut event = None;
    ui.horizontal_wrapped(|ui| {
        for ancestor in ancestors {
            ui.push_id(ancestor.id, |ui| {
                if ui
                    .add(
                        Button::new(RichText::new(ancestor.label).small().weak())
                            .frame(false)
                            .wrap(),
                    )
                    .clicked()
                {
                    event = Some(ancestor.id);
                }
            });
            ui.label(RichText::new("›").weak());
        }
        ui.label(RichText::new(current).small().strong());
    });
    event
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activates_focused_ancestor() {
        let ctx = Context::default();
        let ancestors = [Breadcrumb {
            id: 37,
            label: "Projects",
        }];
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
                Some(37),
            ),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = breadcrumbs(ui, &ancestors, "Current"),
            )
            .textures_delta
            .clear();
            assert_eq!(event, expected);
        }
    }
}

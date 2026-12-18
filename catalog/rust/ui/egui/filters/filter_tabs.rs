//! A wrapping row of single-selection filter controls.

use eframe::egui::{Button, Ui};

/// Displays filters in the supplied order and updates the selected index.
///
/// `None` means no filter is selected. An out-of-range index is reset to
/// `None`, including when the label slice becomes empty. Returns whether the
/// selected value changed. Each tab is a standard keyboard-focusable button,
/// activated with Enter or Space. Keep label order stable or update the
/// index when changing the collection. The caller applies the filter.
pub fn filter_tabs(ui: &mut Ui, labels: &[&str], selected: &mut Option<usize>) -> bool {
    let previous = *selected;
    if selected.is_some_and(|index| index >= labels.len()) {
        *selected = None;
    }
    ui.horizontal_wrapped(|ui| {
        for (index, &label) in labels.iter().enumerate() {
            if ui
                .add(Button::selectable(*selected == Some(index), label).wrap())
                .clicked()
            {
                *selected = Some(index);
            }
        }
    });
    *selected != previous
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2};

    fn frame(
        context: &Context,
        labels: &[&str],
        selected: &mut Option<usize>,
        events: Vec<Event>,
    ) -> bool {
        let mut changed = false;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(116.0, 240.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                changed = filter_tabs(ui, labels, selected);
            },
        );
        output.textures_delta.clear();
        changed
    }

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn keyboard_changes_selection_and_missing_tabs_clear_it() {
        let context = Context::default();
        let labels = ["All items", "Open items", "Closed items"];
        let mut selected = Some(usize::MAX);
        assert!(frame(&context, &labels, &mut selected, Vec::new()));
        assert_eq!(selected, None);
        assert!(!frame(&context, &labels, &mut selected, Vec::new()));

        assert!(!frame(
            &context,
            &labels,
            &mut selected,
            vec![key_press(Key::Tab)]
        ));
        assert!(frame(
            &context,
            &labels,
            &mut selected,
            vec![key_press(Key::Enter)]
        ));
        assert_eq!(selected, Some(0));
        assert!(!frame(
            &context,
            &labels,
            &mut selected,
            vec![key_press(Key::Tab)]
        ));
        assert!(frame(
            &context,
            &labels,
            &mut selected,
            vec![key_press(Key::Space)]
        ));
        assert_eq!(selected, Some(1));
        assert!(!frame(
            &context,
            &labels,
            &mut selected,
            vec![key_press(Key::Enter)]
        ));
        assert!(frame(&context, &[], &mut selected, Vec::new()));
        assert_eq!(selected, None);
    }
}

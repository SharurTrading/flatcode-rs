//! A bounded-height multi-select list with stable option identities.

use std::collections::BTreeSet;

use eframe::egui::{Checkbox, Id, RichText, ScrollArea, Ui};

use crate::select_field::SelectOption;

/// Edits a host-owned set of selected identifiers.
///
/// The complete set of options is supplied each frame. Removed IDs are
/// cleared, while existing disabled selections remain until cleared by
/// the host. Returns whether a value changed.
pub fn multi_select_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    options: &[SelectOption<'_>],
    selected: &mut BTreeSet<u64>,
) -> bool {
    let previous_count = selected.len();
    selected.retain(|id| options.iter().any(|option| option.id == *id));
    let mut changed = selected.len() != previous_count;
    ui.label(RichText::new(label).strong());
    ScrollArea::vertical()
        .id_salt(id)
        .max_height(180.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for option in options {
                ui.push_id(option.id, |ui| {
                    let mut checked = selected.contains(&option.id);
                    if ui
                        .add_enabled(option.enabled, Checkbox::new(&mut checked, option.label))
                        .changed()
                    {
                        if checked {
                            selected.insert(option.id);
                        } else {
                            selected.remove(&option.id);
                        }
                        changed = true;
                    }
                });
            }
        });
    ui.label(
        RichText::new(format!("{} selected", selected.len()))
            .small()
            .weak(),
    );
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn removes_unknown_selection_and_keyboard_toggles_enabled_option() {
        let ctx = Context::default();
        let options = [
            SelectOption {
                id: 1,
                label: "Unavailable",
                enabled: false,
            },
            SelectOption {
                id: 2,
                label: "Available",
                enabled: true,
            },
        ];
        let mut selected = BTreeSet::from([1, 99]);
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [
            (vec![], true),
            (vec![press(Key::Tab)], false),
            (vec![press(Key::Space)], true),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(
                        multi_select_field(
                            ui,
                            Id::unique("options"),
                            "Fields",
                            &options,
                            &mut selected
                        ),
                        expected
                    );
                },
            )
            .textures_delta
            .clear();
        }
        assert_eq!(selected, BTreeSet::from([1, 2]));
    }
}

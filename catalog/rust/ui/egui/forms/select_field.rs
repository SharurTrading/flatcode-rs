//! A labelled single-select dropdown with stable option identities.

use eframe::egui::{ComboBox, Id, Response, RichText, Ui};

/// An available selection value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectOption<'a> {
    /// Stable unique option identifier.
    pub id: u64,
    /// Visible option label.
    pub label: &'a str,
    /// Whether this option may be newly selected.
    pub enabled: bool,
}

/// Result of rendering the select field.
pub struct SelectFieldResponse {
    /// Native combo-box response.
    pub combo: Response,
    /// Whether the selection changed, including removal of a missing ID.
    pub changed: bool,
}

/// Shows a single-select field from a complete set of host choices.
///
/// A selected ID absent from the list is cleared. An existing disabled choice
/// remains visible but cannot be newly selected. Labels need not be unique.
pub fn select_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    options: &[SelectOption<'_>],
    selected: &mut Option<u64>,
) -> SelectFieldResponse {
    let previous = *selected;
    let current = options.iter().find(|option| Some(option.id) == *selected);
    if current.is_none() {
        *selected = None;
    }
    let label_response = ui.label(RichText::new(label).strong());
    let combo = ComboBox::from_id_salt(id)
        .selected_text(current.map_or("Choose an option", |option| option.label))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for option in options {
                ui.push_id(option.id, |ui| {
                    let clicked = ui
                        .add_enabled(
                            option.enabled,
                            eframe::egui::Button::selectable(
                                *selected == Some(option.id),
                                option.label,
                            ),
                        )
                        .clicked();
                    if clicked {
                        *selected = Some(option.id);
                        ui.close();
                    }
                });
            }
        })
        .response
        .labelled_by(label_response.id);
    SelectFieldResponse {
        combo,
        changed: *selected != previous,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn preserves_disabled_selection_and_clears_removed_option() {
        let ctx = Context::default();
        let options = [
            SelectOption {
                id: 4,
                label: "Archived",
                enabled: false,
            },
            SelectOption {
                id: 1,
                label: "Active",
                enabled: true,
            },
        ];
        let mut selected = Some(4);
        ctx.run_ui(RawInput::default(), |ui| {
            assert!(
                !select_field(ui, Id::unique("status"), "Status", &options, &mut selected).changed
            );
            assert_eq!(selected, Some(4));
            assert!(
                select_field(
                    ui,
                    Id::unique("status2"),
                    "Status",
                    &options[1..],
                    &mut selected
                )
                .changed
            );
            assert_eq!(selected, None);
        })
        .textures_delta
        .clear();
        assert_eq!(selected, None);
    }
}

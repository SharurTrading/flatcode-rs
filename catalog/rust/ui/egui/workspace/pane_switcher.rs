//! Stable identity selection for contextual tool panes.
use eframe::egui::Ui;

/// Contextual pane label and availability.
#[derive(Clone, Copy, Debug)]
pub struct PaneChoice<'a> {
    /// Unique pane ID.
    pub id: u64,
    /// Visible tab label.
    pub label: &'a str,
    /// Whether the pane can be selected.
    pub enabled: bool,
}

/// Keeps an enabled selected pane, or falls back to the first enabled pane.
///
/// Disabled panes remain visible but cannot be activated.
pub fn pane_switcher(ui: &mut Ui, choices: &[PaneChoice<'_>], selected: &mut Option<u64>) {
    if !choices
        .iter()
        .any(|choice| choice.enabled && Some(choice.id) == *selected)
    {
        *selected = choices
            .iter()
            .find(|choice| choice.enabled)
            .map(|choice| choice.id);
    }
    ui.horizontal_wrapped(|ui| {
        for choice in choices {
            let button =
                eframe::egui::Button::selectable(*selected == Some(choice.id), choice.label);
            if ui
                .push_id(choice.id, |ui| ui.add_enabled(choice.enabled, button))
                .inner
                .clicked()
            {
                *selected = Some(choice.id);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn removed_selection_falls_back_to_first_enabled_pane() {
        let choices = [
            PaneChoice {
                id: 1,
                label: "Output",
                enabled: false,
            },
            PaneChoice {
                id: 2,
                label: "Problems",
                enabled: true,
            },
        ];
        let mut selected = Some(9);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            pane_switcher(ui, &choices, &mut selected);
        });
        output.textures_delta.clear();
        assert_eq!(selected, Some(2));
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Output"))
        );
    }
    #[test]
    fn empty_choices_clear_selection() {
        let mut selected = Some(1);
        Context::default()
            .run_ui(RawInput::default(), |ui| {
                pane_switcher(ui, &[], &mut selected);
            })
            .textures_delta
            .clear();
        assert_eq!(selected, None);
    }
}

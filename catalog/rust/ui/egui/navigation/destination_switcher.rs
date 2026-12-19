//! A disambiguated destination switcher for recent workspace items.
use eframe::egui::{Button, Label, RichText, Ui, vec2};

/// Destination presentation.
#[derive(Clone, Copy, Debug)]
pub struct Destination<'a> {
    /// Stable unique destination identity.
    pub id: u64,
    /// Filename or destination title.
    pub label: &'a str,
    /// Disambiguating location.
    pub location: &'a str,
}

/// Renders destinations in supplied order, returning at most one activation.
pub fn destination_switcher(
    ui: &mut Ui,
    destinations: &[Destination<'_>],
    active: Option<u64>,
) -> Option<u64> {
    let mut chosen = None;
    if destinations.is_empty() {
        ui.label(RichText::new("No recent destinations").weak());
    }
    for destination in destinations {
        ui.push_id(destination.id, |ui| {
            let response = ui.add(
                Button::selectable(active == Some(destination.id), destination.label)
                    .min_size(vec2(ui.available_width(), 28.0))
                    .truncate(),
            );
            if response.clicked() {
                chosen = Some(destination.id);
            }
            ui.add(Label::new(RichText::new(destination.location).small().weak()).truncate())
                .on_hover_text(destination.location);
        });
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn duplicate_titles_keep_distinct_locations() {
        let destinations = [
            Destination {
                id: 1,
                label: "main.rs",
                location: "client/src",
            },
            Destination {
                id: 2,
                label: "main.rs",
                location: "server/src",
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(destination_switcher(ui, &destinations, Some(2)), None);
        });
        output.textures_delta.clear();
        for label in ["client/src", "server/src"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
    }
}

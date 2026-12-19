//! Focus-scoped keyboard navigation of filtered destination rows.
use crate::{
    destination_switcher::{Destination, destination_switcher},
    selection_cursor::SelectionCursor,
};
use eframe::egui::{Id, Key, Modifiers, RichText, TextEdit, Ui};
/// Local query and navigation cursor.
#[derive(Default, Debug)]
pub struct SearchableDestinations {
    query: String,
    cursor: SelectionCursor,
}
impl SearchableDestinations {
    /// Sets the current filter.
    pub fn set_query(&mut self, query: String) {
        self.query = query;
    }
    /// Renders a filtered destination list and emits an activation.
    ///
    /// Arrow and Enter navigation is consumed only while the search field owns focus.
    pub fn show(&mut self, ui: &mut Ui, id: Id, destinations: &[Destination<'_>]) -> Option<u64> {
        let focused = ui.memory(|memory| memory.has_focus(id));
        let (up, down, enter) = if focused {
            ui.input_mut(|input| {
                (
                    input.consume_key(Modifiers::NONE, Key::ArrowUp),
                    input.consume_key(Modifiers::NONE, Key::ArrowDown),
                    input.consume_key(Modifiers::NONE, Key::Enter),
                )
            })
        } else {
            (false, false, false)
        };
        ui.add(
            TextEdit::singleline(&mut self.query)
                .id(id)
                .hint_text("Search destinations")
                .desired_width(f32::INFINITY),
        );
        let query = self.query.to_lowercase();
        let matches: Vec<_> = destinations
            .iter()
            .copied()
            .filter(|destination| {
                let label = destination.label.to_lowercase();
                let location = destination.location.to_lowercase();
                query
                    .split_whitespace()
                    .all(|term| label.contains(term) || location.contains(term))
            })
            .collect();
        let ids: Vec<_> = matches.iter().map(|destination| destination.id).collect();
        self.cursor.reconcile(&ids);
        if up {
            self.cursor.move_previous(&ids);
        }
        if down {
            self.cursor.move_next(&ids);
        }
        if matches.is_empty() && !self.query.is_empty() {
            ui.label(RichText::new("No matching destinations").weak());
            return None;
        }
        let chosen = destination_switcher(ui, &matches, self.cursor.selected());
        chosen.or_else(|| if enter { self.cursor.selected() } else { None })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, RawInput, Shape};
    #[test]
    fn focused_enter_activates_only_matching_destination() {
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
        let context = Context::default();
        let id = Id::unique("quick");
        let mut search = SearchableDestinations::default();
        search.set_query("MAIN server".into());
        let mut output = context.run_ui(RawInput::default(), |ui| {
            assert_eq!(search.show(ui, id, &destinations), None);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="server/src"))
        );
        assert!(
            !output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="client/src"))
        );
        context.memory_mut(|memory| memory.request_focus(id));
        context
            .run_ui(
                RawInput {
                    events: vec![Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }],
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(search.show(ui, id, &destinations), Some(2));
                },
            )
            .textures_delta
            .clear();
    }
}

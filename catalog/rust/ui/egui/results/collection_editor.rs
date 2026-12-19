//! Filter an ordered collection and apply validated changes through a draft inspector.

use crate::confirm_dialog::{ConfirmPrompt, confirm_dialog};
pub use crate::edit_session::{EditSession, EditableRecord};
use crate::empty_state::empty_state;
use crate::form_dialog::{DialogDecision, DialogTone, FormDialogState};
use crate::search_field::search_field;
use crate::status_badge::{StatusTone, status_badge};
use crate::workbench_palette::WorkbenchTheme;
use crate::workbench_style::workbench_style;
use eframe::egui::{Align, Button, Frame, Id, Layout, RichText, ScrollArea, Ui, vec2};

/// One editor per collection. The application owns the committed rows and file policy.
pub struct CollectionEditor<T> {
    /// Check for a pending draft before replacing a document or closing.
    pub session: EditSession<T>,
    /// Case-insensitive substring filter over the supplied names.
    pub query: String,
    removal: Option<T>,
    confirmation: FormDialogState,
}

impl<T> Default for CollectionEditor<T> {
    fn default() -> Self {
        Self {
            session: EditSession::default(),
            query: String::new(),
            removal: None,
            confirmation: FormDialogState::default(),
        }
    }
}

impl<T: EditableRecord> CollectionEditor<T> {
    /// Draw a list beside its inspector, or above it on narrow screens.
    /// Scope each editor with a stable UI ID. Supply unique IDs, short names,
    /// field widgets and a pure validator. Insert valid rows through the session.
    /// Applies workbench styling within this UI using the host's light or dark mode.
    /// Filtering scans the collection. Rows are virtualized and moves use full order.
    /// Returns true only for an applied edit, reorder or confirmed removal.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        records: &mut Vec<T>,
        name: impl Fn(&T) -> &str,
        fields: impl FnOnce(&mut Ui, &mut T),
        validate: impl Fn(&T) -> Result<(), String>,
    ) -> bool {
        self.session.sync(records);
        ui.scope(|ui| {
            let theme = if ui.visuals().dark_mode {
                WorkbenchTheme::Dark
            } else {
                WorkbenchTheme::Light
            };
            ui.set_style(workbench_style(theme));
            let id = ui.scope_id().with("collection");
            let width = ui.available_width();
            let changed = if width >= 720.0 {
                ui.horizontal_top(|ui| {
                    let list_width = (width * 0.42).min(460.0);
                    ui.allocate_ui_with_layout(
                        vec2(list_width, ui.available_height().clamp(300.0, 530.0)),
                        Layout::top_down(Align::Min),
                        |ui| self.list(ui, id, records, &name, 410.0),
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| self.inspector(ui, records, &name, fields, validate))
                        .inner
                })
                .inner
            } else {
                self.list(ui, id, records, &name, 190.0);
                ui.add_space(8.0);
                self.inspector(ui, records, &name, fields, validate)
            };
            self.confirm_removal(ui, id, records, &name) || changed
        })
        .inner
    }

    fn list(
        &mut self,
        ui: &mut Ui,
        id: Id,
        records: &[T],
        name: &impl Fn(&T) -> &str,
        height: f32,
    ) {
        search_field(ui, id.with("filter"), "Filter", &mut self.query);
        let filter = self.query.trim().to_lowercase();
        let visible: Vec<_> = records
            .iter()
            .filter(|row| filter.is_empty() || name(row).to_lowercase().contains(&filter))
            .collect();
        if visible.is_empty() {
            let (heading, hint) = if records.is_empty() {
                ("No records", "Add a record to begin.")
            } else {
                ("No matches", "Try another name or clear the filter.")
            };
            empty_state(ui, heading, hint, None);
            return;
        }
        ui.weak(format!("{} of {} records", visible.len(), records.len()));
        let dirty = self.session.dirty();
        ScrollArea::vertical()
            .id_salt(id.with("rows"))
            .max_height(height)
            .auto_shrink([false, true])
            .show_rows(ui, 34.0, visible.len(), |ui, range| {
                for row in &visible[range] {
                    let key = row.id();
                    let selected = self.session.selected() == Some(key);
                    ui.push_id(key, |ui| {
                        let button =
                            Button::selectable(selected, (name(row), eframe::egui::Atom::grow()))
                                .min_size(vec2(ui.available_width(), 34.0))
                                .truncate();
                        if ui.add_enabled(!dirty || selected, button).clicked() {
                            self.session.select(records, key);
                        }
                    });
                }
            });
    }

    fn inspector(
        &mut self,
        ui: &mut Ui,
        records: &mut [T],
        name: &impl Fn(&T) -> &str,
        fields: impl FnOnce(&mut Ui, &mut T),
        validate: impl Fn(&T) -> Result<(), String>,
    ) -> bool {
        let Some(key) = self.session.selected() else {
            return false;
        };
        let position = records.iter().position(|row| row.id() == key);
        let frame = Frame::new()
            .fill(ui.visuals().faint_bg_color)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(9)
            .inner_margin(16);
        frame
            .show(ui, |ui| {
                let heading = position.map_or("Removed record", |index| name(&records[index]));
                ui.set_width(ui.available_width());
                ui.spacing_mut().text_edit_width = ui.available_width();
                ui.add(eframe::egui::Label::new(RichText::new(heading).heading()).truncate());
                ui.separator();
                if let Some(draft) = self.session.draft_mut() {
                    ui.push_id(key, |ui| fields(ui, draft));
                }
                ui.add_space(6.0);
                let dirty = self.session.dirty();
                let problem = if self.session.conflict(records) {
                    Some("Record changed elsewhere. Discard to reload.".to_owned())
                } else if let Some(draft) = self.session.draft() {
                    if draft.id() == key {
                        validate(draft).err()
                    } else {
                        Some("Record ID cannot change.".to_owned())
                    }
                } else {
                    None
                };
                if let Some(message) = &problem {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                } else if dirty {
                    status_badge(ui, "Unapplied changes", StatusTone::Warning);
                }
                let can_apply = dirty && problem.is_none();
                let applied = ui
                    .horizontal_wrapped(|ui| {
                        let apply = ui
                            .add_enabled(can_apply, Button::new("Apply").selected(can_apply))
                            .clicked();
                        if ui.add_enabled(dirty, Button::new("Discard")).clicked() {
                            self.session.discard(records);
                        }
                        apply
                    })
                    .inner;
                if applied {
                    return self.session.apply(records, validate) == Ok(true);
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let up = position.is_some_and(|i| i > 0);
                    let down = position.is_some_and(|i| i.saturating_add(1) < records.len());
                    if ui
                        .add_enabled(!dirty && up, Button::new("Move up"))
                        .clicked()
                    {
                        return self.session.move_by(records, -1);
                    }
                    if ui
                        .add_enabled(!dirty && down, Button::new("Move down"))
                        .clicked()
                    {
                        return self.session.move_by(records, 1);
                    }
                    let remove =
                        Button::new(RichText::new("Remove").color(ui.visuals().error_fg_color));
                    if ui.add_enabled(!dirty, remove).clicked() {
                        self.removal = self.session.draft().cloned();
                        self.confirmation.open();
                    }
                    false
                })
                .inner
            })
            .inner
    }

    fn confirm_removal(
        &mut self,
        ui: &mut Ui,
        id: Id,
        records: &mut Vec<T>,
        name: &impl Fn(&T) -> &str,
    ) -> bool {
        let Some(pending) = &self.removal else {
            return false;
        };
        // Confirmation belongs only to the record and version that opened it.
        if self.session.selected() != Some(pending.id())
            || self.session.draft() != Some(pending)
            || self.session.dirty()
        {
            self.removal = None;
            self.confirmation.close();
            return false;
        }
        let prompt = ConfirmPrompt {
            title: "Remove record?",
            consequence: &format!("Remove “{}” from this collection?", name(pending)),
            confirm: "Remove",
            tone: DialogTone::Destructive,
        };
        let Some(choice) = confirm_dialog(ui, id.with("remove"), &mut self.confirmation, prompt)
        else {
            return false;
        };
        self.removal = None;
        choice == DialogDecision::Submit && self.session.remove(records).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    #[derive(Clone, PartialEq)]
    struct Tool(u64, String);
    impl EditableRecord for Tool {
        fn id(&self) -> u64 {
            self.0
        }
    }

    struct Workshop {
        ctx: Context,
        editor: CollectionEditor<Tool>,
        tools: Vec<Tool>,
        width: f32,
    }

    impl Workshop {
        fn new(width: f32) -> Self {
            Self {
                ctx: Context::default(),
                editor: CollectionEditor::default(),
                tools: vec![Tool(1, "Lathe".into()), Tool(2, "Mill".into())],
                width,
            }
        }

        fn draw(&mut self, events: Vec<Event>) -> (bool, Vec<(String, Pos2)>) {
            let mut changed = false;
            let mut output = self.ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, 700.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    changed |= self.editor.show(
                        ui,
                        &mut self.tools,
                        |tool| &tool.1,
                        |ui, tool| {
                            ui.text_edit_singleline(&mut tool.1);
                        },
                        |tool| {
                            if tool.1.is_empty() {
                                Err("Name required".into())
                            } else {
                                Ok(())
                            }
                        },
                    );
                    assert!(ui.min_rect().right() <= self.width + 1.0);
                },
            );
            output.textures_delta.clear();
            let labels = output
                .shapes
                .iter()
                .filter_map(|item| {
                    let Shape::Text(text) = &item.shape else {
                        return None;
                    };
                    let center = Rect::from_min_size(text.pos, text.galley.size()).center();
                    item.clip_rect
                        .contains(center)
                        .then(|| (text.galley.text().to_owned(), center))
                })
                .collect();
            (changed, labels)
        }

        fn click(&mut self, label: &str) -> bool {
            self.draw(vec![]);
            let labels = self.draw(vec![]).1;
            let position = labels
                .iter()
                .rev()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| panic!("Missing {label} in {labels:?}"))
                .1;
            let mut changed = false;
            for pressed in [true, false] {
                changed |= self
                    .draw(vec![
                        Event::PointerMoved(position),
                        Event::PointerButton {
                            pos: position,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ])
                    .0;
            }
            changed
        }
    }

    #[test]
    fn wide_list_uses_the_available_height_for_ten_visible_rows() {
        let mut shop = Workshop::new(1100.0);
        shop.tools = (0..10)
            .map(|key| Tool(key, format!("Tool {key}")))
            .collect();
        shop.draw(vec![]);
        let labels = shop.draw(vec![]).1;
        for key in 0..10 {
            assert!(
                labels
                    .iter()
                    .any(|(label, _)| label == &format!("Tool {key}")),
                "Missing Tool {key} from the visible rows"
            );
        }
    }

    #[test]
    fn inspector_stacks_only_on_narrow_windows_and_keeps_edits_visible() {
        for width in [500.0, 1100.0] {
            let mut shop = Workshop::new(width);
            let labels = shop.draw(vec![]).1;
            let center = |label: &str| labels.iter().find(|(name, _)| name == label).unwrap().1;
            if width < 720.0 {
                assert!(center("Apply").y > center("Mill").y);
            } else {
                assert!(center("Apply").x > center("Mill").x);
            }
            assert!(!shop.click("Mill"));
            assert_eq!(shop.editor.session.selected(), Some(2));
            shop.editor.query = "lathe".into();
            shop.editor.session.draft_mut().unwrap().1.clear();
            assert!(!shop.click("Apply"));
            assert!(!shop.click("Lathe"));
            assert_eq!(shop.editor.session.selected(), Some(2));
            shop.editor.session.draft_mut().unwrap().1 = "Drill".into();
            assert!(shop.click("Apply"));
            assert_eq!(shop.tools[1].1, "Drill");
            assert!(!shop.editor.session.dirty());
        }
    }

    #[test]
    fn reorder_and_discard_preserve_identity() {
        let mut shop = Workshop::new(900.0);
        assert!(shop.click("Move down"));
        assert_eq!(shop.tools[1].0, 1);
        shop.editor.session.draft_mut().unwrap().1 = "Drill".into();
        assert!(!shop.click("Discard"));
        assert_eq!(shop.editor.session.draft().unwrap().1, "Lathe");
        assert!(shop.click("Move up"));
        assert_eq!(shop.tools[0].0, 1);
    }

    #[test]
    fn changing_selection_cancels_the_previous_removal_request() {
        let mut shop = Workshop::new(900.0);
        assert!(!shop.click("Remove"));
        assert!(shop.editor.confirmation.is_open());
        assert!(shop.editor.session.select(&shop.tools, 2));
        assert!(!shop.draw(vec![]).0);
        assert!(!shop.editor.confirmation.is_open());
        assert_eq!(shop.editor.session.selected(), Some(2));
        assert_eq!(shop.tools.len(), 2);
    }

    #[test]
    fn removal_needs_confirmation_for_the_same_record_version() {
        let mut shop = Workshop::new(500.0);
        assert!(!shop.click("Remove"));
        assert!(shop.editor.confirmation.is_open());
        shop.tools[0].1 = "New lathe".into();
        assert!(!shop.draw(vec![]).0);
        assert!(!shop.editor.confirmation.is_open());
        assert_eq!(shop.tools.len(), 2);
        assert!(!shop.click("Remove"));
        assert!(shop.click("Remove"));
        assert_eq!(shop.editor.session.selected(), Some(2));
        assert_eq!(shop.tools.len(), 1);
    }
}

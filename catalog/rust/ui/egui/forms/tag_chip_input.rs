//! Multi-tag chip editor with Enter/comma commit, deduplication and accessible removal.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{
    Button, CornerRadius, Frame, Id, Key, Margin, Modifiers, RichText, Role, Stroke, TextEdit, Ui,
    WidgetInfo, vec2,
};

/// Configuration for [`tag_chip_input`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TagChipSpec<'a> {
    /// Hint text shown inside the inline input field.
    pub placeholder: &'a str,
    /// Optional upper bound on total tags.
    pub max_tags: Option<usize>,
    /// Whether tags may be added or removed.
    pub enabled: bool,
}

/// Outcome of attempting to add one normalized tag candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagCommitOutcome {
    /// Tag was trimmed and appended.
    Added,
    /// Input was empty or whitespace-only.
    Empty,
    /// Duplicate under Unicode lowercase comparison already exists.
    Duplicate,
    /// Maximum tag limit has been reached.
    LimitReached,
}

/// Interaction result emitted by [`tag_chip_input`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagChipResponse {
    /// True if any tag was added or removed this frame.
    pub changed: bool,
    /// Number of tags appended this frame.
    pub added: usize,
    /// Index of a chip explicitly removed this frame.
    pub removed: Option<usize>,
    /// True if at least one candidate was ignored as a duplicate.
    pub rejected_duplicate: bool,
    /// True if at least one candidate was blocked by `max_tags`.
    pub rejected_limit: bool,
}

/// Trims `raw`, rejects empty strings, Unicode lowercase duplicates and values
/// beyond `max_tags`, and appends accepted tags to `tags`.
pub fn commit_tag(tags: &mut Vec<String>, raw: &str, max_tags: Option<usize>) -> TagCommitOutcome {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return TagCommitOutcome::Empty;
    }
    let normalized = trimmed.to_lowercase();
    if tags
        .iter()
        .any(|existing| existing.to_lowercase() == normalized)
    {
        return TagCommitOutcome::Duplicate;
    }
    if let Some(limit) = max_tags
        && tags.len() >= limit
    {
        return TagCommitOutcome::LimitReached;
    }
    tags.push(trimmed.to_owned());
    TagCommitOutcome::Added
}

/// Renders a bordered multi-tag chip editor supporting Enter/comma commit,
/// trimmed nonblank normalization, duplicate prevention, optional max count,
/// removable chip buttons with accessible labels and deterministic IDs.
pub fn tag_chip_input(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    spec: TagChipSpec<'_>,
    tags: &mut Vec<String>,
    draft: &mut String,
) -> TagChipResponse {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut response = TagChipResponse::default();
    let edit_id = id.with("draft_input");
    let focused = ui.memory(|m| m.has_focus(edit_id));
    let enter =
        spec.enabled && focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let border = if focused && spec.enabled {
        Stroke::new(1.5, palette.accent)
    } else {
        Stroke::new(1.0, palette.border)
    };

    ui.push_id(id, |ui| {
        Frame::new()
            .fill(palette.surface)
            .stroke(border)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 5.0);
                    let mut remove_idx = None;
                    for (idx, tag) in tags.iter().enumerate() {
                        if render_chip(ui, palette, tag, spec.enabled) {
                            remove_idx = Some(idx);
                        }
                    }
                    if let Some(idx) = remove_idx {
                        tags.remove(idx);
                        response.removed = Some(idx);
                        response.changed = true;
                    }
                    let at_limit = spec.max_tags.is_some_and(|limit| tags.len() >= limit);
                    let input_enabled = spec.enabled && !at_limit;
                    let edit = ui.add_enabled(
                        input_enabled,
                        TextEdit::singleline(draft)
                            .id(edit_id)
                            .frame(Frame::NONE)
                            .hint_text(if at_limit {
                                "Tag limit reached"
                            } else {
                                spec.placeholder
                            })
                            .desired_width(120.0),
                    );
                    edit.widget_info(|| {
                        WidgetInfo::labeled(Role::TextInput, input_enabled, spec.placeholder)
                    });
                });
            });
    });

    if spec.enabled {
        process_commits(enter, draft, tags, spec.max_tags, &mut response);
    }

    response
}

fn render_chip(ui: &mut Ui, palette: WorkbenchPalette, tag: &str, enabled: bool) -> bool {
    let mut removed = false;
    ui.push_id(tag, |ui| {
        Frame::new()
            .fill(palette.selected)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(7, 2))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(tag).size(12.0).color(palette.text));
                    let remove_label = format!("Remove tag {tag}");
                    let btn = ui
                        .add_enabled(
                            enabled,
                            Button::new(RichText::new("×").size(12.0).color(palette.muted))
                                .frame(false)
                                .min_size(vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&remove_label);
                    btn.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &remove_label));
                    if btn.clicked() && enabled {
                        removed = true;
                    }
                });
            });
    });
    removed
}

fn process_commits(
    enter: bool,
    draft: &mut String,
    tags: &mut Vec<String>,
    max_tags: Option<usize>,
    response: &mut TagChipResponse,
) {
    if draft.contains(',') {
        let trailing_comma = draft.ends_with(',');
        let parts: Vec<String> = draft.split(',').map(str::to_owned).collect();
        let (to_commit, remainder) = if trailing_comma {
            (parts.as_slice(), String::new())
        } else if let Some((last, head)) = parts.split_last() {
            (head, last.clone())
        } else {
            (parts.as_slice(), String::new())
        };
        for part in to_commit {
            record_outcome(commit_tag(tags, part, max_tags), response);
        }
        *draft = remainder;
    }
    if enter {
        let outcome = commit_tag(tags, draft, max_tags);
        record_outcome(outcome, response);
        if matches!(outcome, TagCommitOutcome::Added | TagCommitOutcome::Empty) {
            draft.clear();
        }
    }
}

fn record_outcome(outcome: TagCommitOutcome, response: &mut TagChipResponse) {
    match outcome {
        TagCommitOutcome::Added => {
            response.added = response.added.saturating_add(1);
            response.changed = true;
        }
        TagCommitOutcome::Duplicate => response.rejected_duplicate = true,
        TagCommitOutcome::LimitReached => response.rejected_limit = true,
        TagCommitOutcome::Empty => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Pos2, RawInput, Rect};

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
    fn commit_normalizes_deduplicates_and_enforces_max_tags() {
        let mut tags = Vec::new();
        assert_eq!(
            commit_tag(&mut tags, "   ", Some(2)),
            TagCommitOutcome::Empty
        );
        assert_eq!(
            commit_tag(&mut tags, "  rust ", Some(2)),
            TagCommitOutcome::Added
        );
        assert_eq!(
            commit_tag(&mut tags, "RUST", Some(2)),
            TagCommitOutcome::Duplicate
        );
        assert_eq!(
            commit_tag(&mut tags, "egui", Some(2)),
            TagCommitOutcome::Added
        );
        assert_eq!(
            commit_tag(&mut tags, "ui", Some(2)),
            TagCommitOutcome::LimitReached
        );
        assert_eq!(tags, vec!["rust", "egui"]);
    }

    #[test]
    fn enter_and_comma_commit_while_chip_button_removes_and_disabled_blocks() {
        let spec = TagChipSpec {
            placeholder: "Add tag",
            max_tags: Some(3),
            enabled: true,
        };
        let ctx = Context::default();
        let mut tags = Vec::new();
        let mut draft = String::new();
        let step = |tags: &mut Vec<String>, draft: &mut String, enabled, events| {
            let mut res = TagChipResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 96.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = tag_chip_input(
                        ui,
                        Id::unique("tags_widget"),
                        WorkbenchTheme::Dark,
                        TagChipSpec { enabled, ..spec },
                        tags,
                        draft,
                    );
                },
            );
            out.textures_delta.clear();
            res
        };

        let _ = step(&mut tags, &mut draft, true, vec![]);
        let _ = step(&mut tags, &mut draft, true, vec![key_press(Key::Tab)]);
        draft = "  alpha ".to_owned();
        let added = step(&mut tags, &mut draft, true, vec![key_press(Key::Enter)]);
        assert!(added.changed && added.added == 1 && draft.is_empty());
        assert_eq!(tags, vec!["alpha"]);

        draft = "ALPHA".to_owned();
        let dup = step(&mut tags, &mut draft, true, vec![key_press(Key::Enter)]);
        assert!(!dup.changed && dup.rejected_duplicate && draft == "ALPHA");

        draft = "beta, gamma,".to_owned();
        let batch = step(&mut tags, &mut draft, true, vec![]);
        assert!(batch.changed && batch.added == 2 && draft.is_empty());
        assert_eq!(tags, vec!["alpha", "beta", "gamma"]);

        // Disabled input ignores Enter and keeps existing tags.
        draft = "ignored".to_owned();
        let disabled = step(&mut tags, &mut draft, false, vec![key_press(Key::Enter)]);
        assert!(!disabled.changed && tags.len() == 3);
    }

    #[test]
    fn enter_commits_the_last_candidate_in_a_comma_separated_draft() {
        let mut draft = "alpha, beta".to_owned();
        let mut tags = Vec::new();
        let mut response = TagChipResponse::default();
        process_commits(true, &mut draft, &mut tags, None, &mut response);
        assert_eq!(tags, ["alpha", "beta"]);
        assert_eq!(draft, "");
        assert_eq!(response.added, 2);
    }

    #[test]
    fn unicode_case_duplicates_preserve_the_first_spelling() {
        let mut tags = vec!["Café".to_owned()];
        assert_eq!(
            commit_tag(&mut tags, "CAFÉ", None),
            TagCommitOutcome::Duplicate
        );
        assert_eq!(tags, ["Café"]);
    }

    #[test]
    fn keyboard_activation_removes_existing_chip() {
        let spec = TagChipSpec {
            placeholder: "Add tag",
            max_tags: None,
            enabled: true,
        };
        let ctx = Context::default();
        let mut tags = vec!["stable".to_owned()];
        let mut draft = String::new();
        let step = |tags: &mut Vec<String>, draft: &mut String, events| {
            let mut res = TagChipResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(360.0, 80.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    res = tag_chip_input(
                        ui,
                        Id::unique("tags_rm"),
                        WorkbenchTheme::Light,
                        spec,
                        tags,
                        draft,
                    );
                },
            );
            out.textures_delta.clear();
            res
        };

        let _ = step(&mut tags, &mut draft, vec![]);
        // First Tab focuses the remove button on the "stable" chip.
        let _ = step(&mut tags, &mut draft, vec![key_press(Key::Tab)]);
        let removed = step(&mut tags, &mut draft, vec![key_press(Key::Space)]);
        assert!(removed.changed && removed.removed == Some(0));
        assert_eq!(tags, [] as [String; 0]);
    }
}

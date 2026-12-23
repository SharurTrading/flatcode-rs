use crate::activity_timeline::ActivityEntry;
use crate::close_guard::{CloseGuard, CloseRequest};
use crate::comparison_fields::ComparisonFields;
use crate::conflict_choices::{ConflictChoice, ConflictChoices};
use crate::conflict_review::{ConflictField, conflict_review};
use crate::document_close_dialog::document_close_dialog;
use crate::draft_resolution::DraftResolution;
use crate::filtered_activity::FilteredActivity;
use crate::pinned_inspection::PinnedInspection;
use crate::pinned_inspector::pinned_inspector;
use crate::property_comparison::ComparedProperty;
use crate::replace_preview_panel::ReplacePreviewPanel;
use crate::source_comparison::{ComparisonPane, source_comparison};
use crate::source_find_bar::SourceFindBar;
use crate::wizard_controls::{WizardEvent, wizard_controls};
use crate::wizard_progress::WizardProgress;
use eframe::egui::{
    Context, Event, FullOutput, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, vec2,
};
use std::collections::BTreeSet;
use std::num::NonZeroUsize;

const WIDTH: f32 = 480.0;

fn frame<R>(
    context: &Context,
    width: f32,
    events: Vec<Event>,
    mut render: impl FnMut(&mut Ui) -> R,
) -> (R, FullOutput) {
    let mut result = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
            events,
            ..Default::default()
        },
        |ui| result = Some(render(ui)),
    );
    output.textures_delta.clear();
    (result.unwrap(), output)
}

fn labels(output: &FullOutput) -> Vec<&str> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        })
        .collect()
}

fn click<R>(
    context: &Context,
    width: f32,
    caption: &str,
    occurrence: usize,
    mut render: impl FnMut(&mut Ui) -> R,
) -> (R, FullOutput) {
    // Modal areas may need a layout pass before painting their controls.
    frame(context, width, vec![], &mut render);
    let (_, output) = frame(context, width, vec![], &mut render);
    let position = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == caption => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        })
        .nth(occurrence)
        .unwrap_or_else(|| panic!("missing control {caption}: {:?}", labels(&output)));
    frame(
        context,
        width,
        vec![Event::PointerMoved(position)],
        &mut render,
    );
    let pointer = |pressed| Event::PointerButton {
        pos: position,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(context, width, vec![pointer(true)], &mut render);
    frame(context, width, vec![pointer(false)], render)
}

#[test]
fn conflict_review_retains_choices_by_identity_and_requires_resolution_of_new_fields() {
    let context = Context::default();
    let mut choices = ConflictChoices::default();
    let fields = [
        ConflictField {
            id: 10,
            label: "Owner",
            local: "Ada",
            incoming: "Grace",
        },
        ConflictField {
            id: 20,
            label: "Mode",
            local: "Draft",
            incoming: "Ready",
        },
    ];
    let render = |ui: &mut Ui| conflict_review(ui, &fields, &mut choices);
    assert!(!click(&context, WIDTH, "Use incoming", 1, render).0);
    assert_eq!(choices.choice(10), None);
    assert_eq!(choices.choice(20), Some(ConflictChoice::Incoming));
    assert_eq!(choices.unresolved(), 1);
    let render = |ui: &mut Ui| conflict_review(ui, &fields, &mut choices);
    assert!(click(&context, WIDTH, "Keep local", 0, render).0);
    assert_eq!(choices.choice(10), Some(ConflictChoice::Local));

    let fields = [
        fields[1],
        ConflictField {
            id: 30,
            label: "Region",
            local: "West",
            incoming: "East",
        },
    ];
    let render = |ui: &mut Ui| conflict_review(ui, &fields, &mut choices);
    assert!(!frame(&context, WIDTH, vec![], render).0);
    assert_eq!(choices.choice(10), None);
    assert_eq!(choices.choice(20), Some(ConflictChoice::Incoming));
    let render = |ui: &mut Ui| conflict_review(ui, &fields, &mut choices);
    assert!(click(&context, WIDTH, "Keep local", 1, render).0);
    assert_eq!(choices.choice(10), None);
    assert_eq!(choices.choice(20), Some(ConflictChoice::Incoming));
    assert_eq!(choices.choice(30), Some(ConflictChoice::Local));
}

#[test]
fn document_close_dialog_save_targets_pending_id_and_acknowledges_only_submitted_draft() {
    let context = Context::default();
    let mut guard = CloseGuard::default();
    let mut draft = DraftResolution::new(String::from("original"));
    draft.edit().push('!');
    assert_eq!(
        guard.request(41, draft.is_dirty()),
        CloseRequest::Confirm(41)
    );
    assert_eq!(guard.request(99, false), CloseRequest::None);
    let render =
        |ui: &mut Ui| document_close_dialog(ui.ctx(), Id::unique("close"), "notes.txt", &mut guard);
    assert_eq!(
        click(&context, WIDTH, "Save", 0, render).0,
        CloseRequest::Save(41)
    );
    assert_eq!(guard.pending(), None);

    let submitted = draft.sent();
    draft.edit().push('?');
    draft.saved(submitted);
    assert!(draft.is_dirty());
    assert_eq!(
        guard.request(41, draft.is_dirty()),
        CloseRequest::Confirm(41)
    );
    let render =
        |ui: &mut Ui| document_close_dialog(ui.ctx(), Id::unique("close"), "notes.txt", &mut guard);
    assert_eq!(
        click(&context, WIDTH, "Discard changes", 0, render).0,
        CloseRequest::Close(41)
    );
    draft.discard();
    assert_eq!(draft.draft(), "original!");
    assert!(!draft.is_dirty());
    assert_eq!(guard.pending(), None);
}

#[test]
fn replace_preview_panel_applies_over_current_source_only_and_disables_noop_candidates() {
    let context = Context::default();
    let mut panel = ReplacePreviewPanel {
        needle: "é".into(),
        replacement: "é".into(),
    };
    let source = "é é";
    assert_eq!(
        click(&context, WIDTH, "Apply replacements", 0, |ui| panel
            .show(ui, source))
        .0,
        None
    );
    panel.replacement = "é!".into();
    let (candidate, output) = frame(&context, WIDTH, vec![], |ui| panel.show(ui, source));
    assert_eq!(candidate, None);
    assert!(labels(&output).contains(&"é! é!"));
    assert_eq!(
        click(&context, WIDTH, "Apply replacements", 0, |ui| panel
            .show(ui, "missing"))
        .0,
        None
    );
    assert_eq!(
        click(&context, WIDTH, "Apply replacements", 0, |ui| panel
            .show(ui, "xéé"))
        .0,
        Some("xé!é!".to_owned())
    );
}

#[test]
fn source_comparison_switches_version_and_remembers_selection_across_resize() {
    let context = Context::default();
    let mut pane = ComparisonPane::After;
    let mut render = |ui: &mut Ui| {
        source_comparison(
            ui,
            Id::unique("comparison"),
            "prior\n",
            "updated",
            &mut pane,
        );
    };
    let ((), output) = frame(&context, WIDTH, vec![], &mut render);
    assert!(labels(&output).contains(&"updated"));
    assert!(!labels(&output).contains(&"prior"));
    let ((), output) = click(&context, WIDTH, "Before", 0, &mut render);
    assert!(labels(&output).contains(&"prior"));
    assert!(labels(&output).contains(&"    2"));
    assert!(!labels(&output).contains(&"updated"));
    let ((), output) = frame(&context, 900.0, vec![], &mut render);
    assert!(labels(&output).contains(&"prior"));
    assert!(labels(&output).contains(&"updated"));
    let ((), output) = frame(&context, WIDTH, vec![], render);
    assert!(labels(&output).contains(&"prior"));
    assert!(!labels(&output).contains(&"updated"));
    assert_eq!(pane, ComparisonPane::Before);
}

#[test]
fn source_find_bar_navigation_wraps_unicode_ranges_and_resets_after_editing_query_or_source() {
    let context = Context::default();
    let mut bar = SourceFindBar::default();
    let source = "é x é";
    click(&context, WIDTH, "Find in document", 0, |ui| {
        bar.show(ui, source)
    });
    assert_eq!(
        frame(&context, WIDTH, vec![Event::Text("é".into())], |ui| bar
            .show(ui, source))
        .0,
        Some(0..2)
    );
    let (range, output) = click(&context, WIDTH, "Previous", 0, |ui| bar.show(ui, source));
    assert_eq!(range, Some(5..7));
    assert!(labels(&output).contains(&"2 / 2"));
    assert_eq!(
        click(&context, WIDTH, "Next", 0, |ui| bar.show(ui, source)).0,
        Some(0..2)
    );
    assert_eq!(
        click(&context, WIDTH, "Next", 0, |ui| bar.show(ui, source)).0,
        Some(5..7)
    );
    let (range, output) = frame(&context, WIDTH, vec![], |ui| bar.show(ui, "xé"));
    assert_eq!(range, Some(1..3));
    assert!(labels(&output).contains(&"1 / 1"));
    bar.set_query("x".into());
    assert_eq!(
        frame(&context, WIDTH, vec![], |ui| bar.show(ui, "xé")).0,
        Some(0..1)
    );
}

#[test]
fn comparison_fields_combines_interactive_search_and_change_filter_for_additions() {
    let context = Context::default();
    let mut panel = ComparisonFields::default();
    let fields = [
        ComparedProperty {
            label: "Access",
            before: None,
            after: Some("Admin"),
        },
        ComparedProperty {
            label: "Contact",
            before: Some("Admin"),
            after: Some("Admin"),
        },
        ComparedProperty {
            label: "Location",
            before: Some("Other"),
            after: Some("Home"),
        },
    ];
    let mut render = |ui: &mut Ui| panel.show(ui, &fields);
    click(&context, WIDTH, "Filter differences", 0, &mut render);
    let ((), output) = frame(
        &context,
        WIDTH,
        vec![Event::Text("ADMIN".into())],
        &mut render,
    );
    assert!(labels(&output).contains(&"Access"));
    assert!(labels(&output).contains(&"Contact"));
    assert!(!labels(&output).contains(&"Location"));
    let ((), output) = click(&context, WIDTH, "Changed fields only", 0, render);
    let visible = labels(&output);
    assert!(visible.contains(&"Access"));
    assert!(visible.contains(&"(absent)"));
    assert!(visible.contains(&"Admin"));
    assert!(!visible.contains(&"Contact"));
    assert!(!visible.contains(&"Location"));
    assert!(panel.changed_only);
}

#[test]
fn filtered_activity_search_responds_to_typing_and_preserves_host_order_after_refresh() {
    let context = Context::default();
    let mut panel = FilteredActivity::default();
    let entries = [
        ActivityEntry {
            time: "10:30",
            title: "Edited",
            detail: "README",
            highlighted: true,
        },
        ActivityEntry {
            time: "10:00",
            title: "Created",
            detail: "README",
            highlighted: false,
        },
        ActivityEntry {
            time: "09:30",
            title: "Edited",
            detail: "readme guide",
            highlighted: false,
        },
    ];
    let mut render = |ui: &mut Ui| panel.show(ui, &entries);
    click(&context, WIDTH, "Search activity", 0, &mut render);
    let ((), output) = frame(
        &context,
        WIDTH,
        vec![Event::Text("EDITED readme".into())],
        render,
    );
    let visible = labels(&output);
    assert!(!visible.contains(&"10:00"));
    assert!(!visible.contains(&"Created"));
    let times: Vec<_> = visible
        .into_iter()
        .filter(|label| label.contains(':'))
        .collect();
    assert_eq!(times, ["10:30", "09:30"]);
    let ((), output) = frame(&context, WIDTH, vec![], |ui| {
        panel.show(ui, &[entries[2], entries[0]]);
    });
    let times: Vec<_> = labels(&output)
        .into_iter()
        .filter(|label| label.contains(':'))
        .collect();
    assert_eq!(times, ["09:30", "10:30"]);
    let ((), output) = frame(&context, WIDTH, vec![], |ui| panel.show(ui, &entries[1..2]));
    assert!(labels(&output).contains(&"No matching activity"));
}

#[test]
fn pinned_inspector_uses_ui_pin_and_unpin_and_recovers_from_deleted_target() {
    let context = Context::default();
    let mut inspection = PinnedInspection::default();
    inspection.follow(Some(10));
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    assert_eq!(click(&context, WIDTH, "Pin", 0, render).0, Some(10));
    assert!(inspection.is_pinned());
    inspection.follow(Some(20));
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    assert_eq!(frame(&context, WIDTH, vec![], render).0, Some(10));
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    assert_eq!(click(&context, WIDTH, "Unpin", 0, render).0, Some(20));
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    assert_eq!(click(&context, WIDTH, "Pin", 0, render).0, Some(20));
    inspection.follow(Some(30));
    inspection.reconcile(&BTreeSet::from([30]));
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    assert_eq!(frame(&context, WIDTH, vec![], render).0, Some(30));
    assert!(!inspection.is_pinned());
    inspection.reconcile(&BTreeSet::new());
    let render = |ui: &mut Ui| pinned_inspector(ui, &mut inspection, "Details", |_, id| id);
    let (target, output) = click(&context, WIDTH, "Pin", 0, render);
    assert_eq!(target, None);
    assert!(labels(&output).contains(&"Select an item to inspect"));
    assert!(!inspection.is_pinned());
}

#[test]
fn wizard_controls_gate_next_and_finish_with_back_available_even_when_invalid() {
    let context = Context::default();
    let mut progress = WizardProgress::new(NonZeroUsize::new(2).unwrap());
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, false);
    assert_eq!(
        click(&context, WIDTH, "Next", 0, render).0,
        WizardEvent::None
    );
    assert_eq!(progress.index(), 0);
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, true);
    assert_eq!(
        click(&context, WIDTH, "Next", 0, render).0,
        WizardEvent::Next
    );
    assert_eq!(progress.index(), 1);
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, false);
    assert_eq!(
        click(&context, WIDTH, "Finish", 0, render).0,
        WizardEvent::None
    );
    assert_eq!(progress.index(), 1);
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, false);
    assert_eq!(
        click(&context, WIDTH, "Back", 0, render).0,
        WizardEvent::Back
    );
    assert_eq!(progress.index(), 0);
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, true);
    assert_eq!(
        click(&context, WIDTH, "Next", 0, render).0,
        WizardEvent::Next
    );
    let render = |ui: &mut Ui| wizard_controls(ui, &mut progress, true);
    assert_eq!(
        click(&context, WIDTH, "Finish", 0, render).0,
        WizardEvent::Finish
    );
    assert_eq!(progress.index(), 1);
}

modules! {
    "ui.egui.close_guard@0.1.0" => "close_guard.rs" {
        binding: stringify!(use app_components::close_guard::CloseGuard;),
        interface: "CloseGuard::request, resolve, pending",
        name: "Pending document close guard",
        purpose: "Defer closure of dirty documents and resolve a single explicit pending close decision by identity.",
        assumption: "Caller invokes actual close or save, and sends acknowledgement only for this document.",
        example: "Protect unsaved documents when a tab is closed.",
        requires: &[],
        aliases: &["unsaved close", "dirty tab confirmation"],
    }
    "ui.egui.conflict_choices@0.1.0" => "conflict_choices.rs" {
        binding: stringify!(use app_components::conflict_choices::ConflictChoices;),
        interface: "ConflictChoices::choose, reconcile, unresolved, choice",
        name: "Conflict resolution choices",
        purpose: "Track explicit local or incoming choices per conflict and reject resolutions for IDs outside the current conflict batch.",
        assumption: "Supply stable unique IDs for the current batch and clear the state when changing batches.",
        example: "Resolve a set of independent conflicting fields.",
        requires: &[],
        aliases: &["merge choices", "conflict resolution state"],
    }
    "ui.egui.conflict_review@0.1.0" => "conflict_review.rs" {
        architecture: true,
        binding: stringify!(use app_components::conflict_review::conflict_review;),
        interface: "conflict_review(ui, &[ConflictField], &mut ConflictChoices) -> bool",
        name: "Field conflict resolution review",
        purpose: "Show local and incoming values, collect explicit independent choices and report completeness.",
        assumption: "Use stable conflict IDs for one batch; host applies chosen values after verifying source revisions.",
        example: "Resolve conflicting configuration or record edits.",
        requires: &["ui.egui.conflict_choices@0.1.0"],
        aliases: &["merge conflict UI", "local incoming comparison"],
    }
    "ui.egui.document_close_dialog@0.1.0" => "document_close_dialog.rs" {
        architecture: true,
        binding: stringify!(use app_components::document_close_dialog::document_close_dialog;),
        interface: "document_close_dialog(ctx, id, document, &mut CloseGuard) -> CloseRequest",
        name: "Unsaved document close dialogue",
        purpose: "Display explicit cancel, save and discard choices scoped to a pending document.",
        assumption: "Supply current pending document label and handle the resulting request in the host.",
        example: "Protect a document tab from accidental closure.",
        requires: &["ui.egui.close_guard@0.1.0"],
        aliases: &["save discard cancel", "unsaved changes dialog"],
    }
    "ui.egui.draft_history@0.1.0" => "draft_history.rs" {
        binding: stringify!(use app_components::draft_history::DraftHistory;),
        interface: "DraftHistory<T>::new, edit, undo, redo, current",
        name: "Bounded draft undo history",
        purpose: "Maintain bounded undo and redo with caller-defined groups of adjacent edits; truncate redo on a divergent edit.",
        assumption: "Each supplied draft is a complete comparable snapshot; capacity counts undo transactions.",
        example: "Undo a settings edit transaction.",
        requires: &[],
        aliases: &["undo redo", "snapshot editor", "draft history"],
    }
    "ui.egui.draft_resolution@0.1.0" => "draft_resolution.rs" {
        binding: stringify!(use app_components::draft_resolution::DraftResolution;),
        interface: "DraftResolution<T>::new, edit, saved, discard, is_dirty",
        name: "Draft save acknowledgement",
        purpose: "Track dirty state against the acknowledged snapshot, preserving edits made during an in-flight save.",
        assumption: "The host sends the snapshot returned by sent and acknowledges only the latest ordered successful save.",
        example: "Keep unsaved indicators accurate while a background save runs.",
        requires: &[],
        aliases: &["dirty state", "save acknowledgement", "editor snapshot"],
    }
    "ui.egui.line_review@0.1.0" => "line_review.rs" {
        binding: stringify!(use app_components::line_review::line_review;),
        interface: "line_review(ui, &[ReviewLine])",
        name: "Aligned line change review",
        purpose: "Render caller-aligned changes with old and new line numbers and textual change markers.",
        assumption: "The caller computes the diff and supplies valid line numbering.",
        example: "Review a patch without interpreting syntax or changing source.",
        requires: &[],
        aliases: &["unified diff", "patch lines"],
    }
    "ui.egui.literal_replace@0.1.0" => "literal_replace.rs" {
        binding: stringify!(use app_components::literal_replace::literal_replace;),
        interface: "literal_replace(text, needle, replacement) -> Option<ReplacementPreview>",
        name: "Literal replace preview",
        purpose: "Prepare a non-overlapping literal replacement preview and count without mutating the document.",
        assumption: "Use a case-sensitive UTF-8 needle; an empty needle is rejected.",
        example: "Preview replacing an identifier before applying changes.",
        requires: &[],
        aliases: &["find and replace", "replace all preview"],
    }
    "ui.egui.match_cursor@0.1.0" => "match_cursor.rs" {
        binding: stringify!(use app_components::match_cursor::MatchCursor;),
        interface: "MatchCursor::new, next_match, previous_match, current, reset",
        name: "Text match navigation",
        purpose: "Cycle through non-overlapping literal UTF-8 matches with wrapping navigation and source byte ranges.",
        assumption: "Reset after source or query changes. An empty query yields no matches.",
        example: "Navigate find results in a source editor.",
        requires: &[],
        aliases: &["find next", "match navigator"],
    }
    "ui.egui.replace_preview_panel@0.1.0" => "replace_preview_panel.rs" {
        architecture: true,
        binding: stringify!(use app_components::replace_preview_panel::ReplacePreviewPanel;),
        interface: "ReplacePreviewPanel::default().show(ui, text) -> Option<String>",
        name: "Find and replace preview panel",
        purpose: "Compute a literal replacement preview and offer apply only when there are changes.",
        assumption: "Caller owns source text and applies a returned candidate only to the displayed version.",
        example: "Preview multi-occurrence text changes in an editor.",
        requires: &["ui.egui.literal_replace@0.1.0"],
        aliases: &["replace dialog", "search replace", "preview changes"],
    }
    "ui.egui.source_comparison@0.1.0" => "source_comparison.rs" {
        architecture: true,
        binding: stringify!(use app_components::source_comparison::source_comparison;),
        interface: "source_comparison(ui, id, before, after, &mut ComparisonPane)",
        name: "Adaptive source comparison",
        purpose: "Present independent numbered source previews side by side or switch between versions in narrow layouts.",
        assumption: "Provide a stable comparison ID and caller-owned narrow pane selection.",
        example: "Inspect original and proposed document text.",
        requires: &["ui.egui.pane_switcher@0.1.0", "ui.egui.source_listing@0.1.0"],
        aliases: &["side by side diff", "compare versions"],
    }
    "ui.egui.source_find_bar@0.1.0" => "source_find_bar.rs" {
        architecture: true,
        binding: stringify!(use app_components::source_find_bar::SourceFindBar;),
        interface: "SourceFindBar::default().show(ui, text) -> Option<Range<usize>>",
        name: "Source find controls",
        purpose: "Expose find text, result position and previous/next actions against the current document.",
        assumption: "The host uses the returned UTF-8 byte range for highlighting; current source is supplied each frame.",
        example: "Locate text in a source viewer or editable document.",
        requires: &["ui.egui.match_cursor@0.1.0"],
        aliases: &["find bar", "in document search"],
    }
    "ui.egui.source_listing@0.1.0" => "source_listing.rs" {
        binding: stringify!(use app_components::source_listing::source_listing;),
        interface: "source_listing(ui, id, source, highlighted)",
        name: "Scrollable source listing",
        purpose: "Display selectable monospaced source lines with line numbers and optional highlighted one-based line.",
        assumption: "Provide UTF-8 source and a stable listing ID.",
        example: "Inspect source near a diagnostic or search result.",
        requires: &[],
        aliases: &["source preview", "code viewer", "line numbers"],
    }
}

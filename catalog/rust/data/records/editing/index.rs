modules! {
    "data.edit_session@0.1.0" => "edit_session.rs" {
        binding: stringify!(use app_components::edit_session::EditSession;),
        interface: "EditSession<T> · sync, select, draft_mut, dirty, apply, discard, insert, move_by, remove",
        name: "Ordered record edits",
        purpose: "Keep a stable selection, validate a draft and reject conflicting edits.",
        assumption: "Implement EditableRecord::id with unique stable u64 IDs. Clone independent snapshots. Equality must be reflexive and cover every field apply replaces. Use a pure validator. Insert valid records only.",
        example: "editor.apply(&mut parts, validate_part)",
        requires: &[],
        aliases: &["edit a collection", "draft validation", "edit and commit a draft", "saved record", "reorder records"],
    }
    "data.command_undo_stack@0.1.0" => "command_undo_stack.rs" {
        binding: stringify!(use app_components::command_undo_stack::CommandUndoStack;),
        interface: "CommandUndoStack::new(max_depth) · push(undo, redo, coalesce_key), undo(), redo(), clear()",
        name: "Bounded undo and redo command stack",
        purpose: "Store reversible (undo, redo) payloads up to a depth bound with optional adjacent coalescing and redo truncation on divergent push.",
        assumption: "Coalescing merges only adjacent matching Some keys while keeping the earliest undo value. Zero depth retains no history.",
        example: "CommandUndoStack::new(64)",
        requires: &[],
        aliases: &["undo redo stack", "command history", "coalesced edits", "bounded history"],
    }
    "data.dirty_field_tracker@0.1.0" => "dirty_field_tracker.rs" {
        binding: stringify!(use app_components::dirty_field_tracker::DirtyFieldTracker;),
        interface: "DirtyFieldTracker::new(initial) · set_field, remove_field, begin_save, acknowledge_save, diff, is_dirty",
        name: "Async-safe dirty field tracker",
        purpose: "Diff a live draft map against its last-acknowledged snapshot and apply async save acknowledgements without discarding edits made while saving.",
        assumption: "Pass the sent snapshot to acknowledge_save so server normalizations apply only to fields untouched during the in-flight save.",
        example: "DirtyFieldTracker::new(initial_fields)",
        requires: &[],
        aliases: &["dirty fields", "draft diff", "async save race", "form dirty tracking"],
    }
}

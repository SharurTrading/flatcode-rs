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
}

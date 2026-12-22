modules! {
    "ui.egui.confirm_dialog@0.1.0" => "confirm_dialog.rs" {
        binding: stringify!(use app_components::confirm_dialog::confirm_dialog;),
        interface: "confirm_dialog(ui, id, &mut FormDialogState, ConfirmPrompt) -> Option<DialogDecision>",
        name: "Explicit confirmation dialog",
        purpose: "Show action consequences and distinguish affirmative and cancel requests.",
        assumption: "The host supplies accurate consequence text and applies the decision.",
        example: "Confirm removal of a selected record.",
        requires: &["ui.egui.form_dialog@0.1.0"],
        aliases: &["confirmation modal", "destructive action", "confirm prompt"],
    }
    "ui.egui.form_dialog@0.1.0" => "form_dialog.rs" {
        binding: stringify!(use app_components::form_dialog::form_dialog;),
        interface: "form_dialog(ui, id, &mut FormDialogState, FormDialogView, content) -> FormDialogResponse<R>",
        name: "Modal form dialog",
        purpose: "Compose a modal title, scrollable content and validation-sensitive submit or cancel action.",
        assumption: "The caller supplies same-frame validity and handles completion.",
        example: "Create or edit a record in a modal form.",
        requires: &[],
        aliases: &["modal form", "dialog shell", "validation dialog"],
    }
    "ui.egui.notification_center@0.1.0" => "notification_center.rs" {
        binding: stringify!(use app_components::notification_center::notification_center;),
        interface: "notification_center(ui, id, &[NotificationItem]) -> Option<NotificationEvent>",
        name: "Notification center",
        purpose: "Present notifications and unread count with open, dismiss and mark-read requests.",
        assumption: "Supply stable unique notification IDs and caller-owned read state.",
        example: "Review recent record changes.",
        requires: &[],
        aliases: &["notification inbox", "unread activity", "notification list"],
    }
    "ui.egui.shortcuts_dialog@0.1.0" => "shortcuts_dialog.rs" {
        binding: stringify!(use app_components::shortcuts_dialog::shortcuts_dialog;),
        interface: "shortcuts_dialog(ui, id, &mut ShortcutsDialogState, &[ShortcutGroup])",
        name: "Keyboard shortcut reference",
        purpose: "Display searchable grouped bindings using platform-aware shortcut names.",
        assumption: "The host supplies its actual shortcut bindings.",
        example: "Show shortcuts for navigation and editing.",
        requires: &[],
        aliases: &["shortcut help", "keyboard reference", "hotkeys"],
    }
    "ui.egui.toast_stack@0.1.0" => "toast_stack.rs" {
        binding: stringify!(use app_components::toast_stack::toast_stack;),
        interface: "toast_stack(ui, id, &mut Vec<Toast>, now_ms) -> ToastUpdate",
        name: "Transient toast stack",
        purpose: "Show dismissible notifications with deterministic expiry from caller-provided monotonic time.",
        assumption: "Supply unique IDs and a monotonic millisecond clock.",
        example: "Announce a saved record or failed action.",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["toast notifications", "transient alerts", "expiry"],
    }
    "ui.egui.notification_history@0.1.0" => "notification_history.rs" {
        binding: stringify!(use app_components::notification_history::NotificationHistory;),
        interface: "NotificationHistory::new(max_entries) · len, is_empty, push, mark_read, mark_all_read, dismiss, unread_count, visible(HistoryFilter)",
        name: "Bounded notification history log",
        purpose: "Retain deduplicated newest-first notifications under a fixed cap with unread, alert filtering and read acknowledgement.",
        assumption: "Caller supplies unique IDs and formatted timestamps. Zero capacity retains no items.",
        example: "let unread = history.visible(HistoryFilter::Unread);",
        requires: &[],
        aliases: &["notification log", "alert history", "bounded inbox", "notification history"],
    }
    "ui.egui.context_menu_actions@0.1.0" => "context_menu_actions.rs" {
        binding: stringify!(use app_components::context_menu_actions::context_menu_items;),
        interface: "context_menu_items(ui, WorkbenchTheme, &[ContextMenuEntry]) -> Option<u64>",
        name: "Declarative context menu",
        purpose: "Render grouped menu actions with separators, shortcut hints, disabled states and destructive emphasis.",
        assumption: "Leading and duplicate separators are collapsed automatically.",
        example: "context_menu_items(ui, theme, &entries)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["context menu", "right click menu", "action popup"],
    }
    "ui.egui.popover_state@0.1.0" => "popover_state.rs" {
        binding: stringify!(use app_components::popover_state::PopoverState;),
        interface: "PopoverState::open, close, toggle, handle_escape, handle_outside_click, is_open, anchor_id",
        name: "Anchored popover lifecycle state",
        purpose: "Track open, re-anchor, toggle, Escape and outside-click dismissal with focus restoration targets that avoid stealing focus on outside click.",
        assumption: "Caller executes ctx.memory_mut(|m| m.request_focus(target)) when a restore target is returned.",
        example: "if let Some(target) = popover.handle_escape() { /* restore focus */ }",
        requires: &[],
        aliases: &["popover lifecycle", "dropdown state", "focus restore"],
    }
    "ui.egui.dialog_stack@0.1.0" => "dialog_stack.rs" {
        binding: stringify!(use app_components::dialog_stack::DialogStack;),
        interface: "DialogStack::new(max_depth) · push, pop, handle_escape, handle_confirm, is_top, top",
        name: "Bounded modal dialog stack",
        purpose: "Coordinate layered dialogs with deduplicating ID promotion, max depth enforcement, top-only Escape/confirm handling and focus restore metadata.",
        assumption: "Supply stable unique egui Ids and keep non-dismissible layers guarded by explicit actions.",
        example: "if let Some(entry) = stack.handle_escape() { /* restore focus */ }",
        requires: &[],
        aliases: &["modal stack", "dialog layers", "nested dialogs"],
    }
}

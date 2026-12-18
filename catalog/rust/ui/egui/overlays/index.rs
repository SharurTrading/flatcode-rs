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
        aliases: &["notification inbox", "unread activity", "notification history"],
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
}

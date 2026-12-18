//! Scrollable history of notifications with explicit read and dismissal actions.

use eframe::egui::{Button, Id, Label, RichText, ScrollArea, Ui};

/// A read-only notification record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationItem<'a> {
    /// Stable unique notification ID.
    pub id: u64,
    /// Visible heading.
    pub title: &'a str,
    /// Supplemental detail.
    pub detail: &'a str,
    /// Caller-formatted time.
    pub time: &'a str,
    /// Whether this notification has been read.
    pub read: bool,
}

/// Notification action emitted to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationEvent {
    /// Open the indicated notification.
    Open(u64),
    /// Dismiss the indicated notification.
    Dismiss(u64),
    /// Mark all shown notifications as read.
    MarkAllRead,
}

/// Renders notifications in caller-defined order and returns an action.
///
/// The unread count and visual labels derive from supplied state. The
/// caller applies read, dismissal and navigation requests.
pub fn notification_center(
    ui: &mut Ui,
    id: Id,
    notifications: &[NotificationItem<'_>],
) -> Option<NotificationEvent> {
    let unread = notifications.iter().filter(|item| !item.read).count();
    let mut event = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Notifications ({unread} unread)")).strong());
        if ui
            .add_enabled(unread != 0, Button::new("Mark all read"))
            .clicked()
        {
            event = Some(NotificationEvent::MarkAllRead);
        }
    });
    ui.separator();
    if notifications.is_empty() {
        ui.label(RichText::new("No notifications").weak());
    }
    ScrollArea::vertical()
        .id_salt(id)
        .max_height(380.0)
        .show(ui, |ui| {
            for item in notifications {
                ui.push_id(item.id, |ui| {
                    let heading = if item.read {
                        RichText::new(item.title)
                    } else {
                        RichText::new(item.title).strong()
                    };
                    if ui.add(Button::new(heading).frame(false).wrap()).clicked() {
                        event = Some(NotificationEvent::Open(item.id));
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(item.time).small().weak());
                        if !item.read {
                            ui.label(
                                RichText::new("Unread")
                                    .small()
                                    .color(ui.visuals().hyperlink_color),
                            );
                        }
                    });
                    ui.add(Label::new(RichText::new(item.detail).small().weak()).wrap());
                    if ui.small_button("Dismiss").clicked() {
                        event = Some(NotificationEvent::Dismiss(item.id));
                    }
                    ui.separator();
                });
            }
        });
    event
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_marks_notifications_read_and_opens_item() {
        let ctx = Context::default();
        let items = [NotificationItem {
            id: 4,
            title: "Saved",
            detail: "Record updated",
            time: "Now",
            read: false,
        }];
        let mut event = None;
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [
            (vec![], None),
            (vec![press(Key::Tab)], None),
            (
                vec![press(Key::Enter)],
                Some(NotificationEvent::MarkAllRead),
            ),
            (vec![press(Key::Tab)], None),
            (vec![press(Key::Space)], Some(NotificationEvent::Open(4))),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = notification_center(ui, Id::unique("notifications"), &items),
            )
            .textures_delta
            .clear();
            assert_eq!(event, expected);
        }
    }
}

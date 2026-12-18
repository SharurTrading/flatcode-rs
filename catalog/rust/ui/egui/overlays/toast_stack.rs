//! Dismissible transient notifications with caller-injected time.

use eframe::egui::{
    Align, Align2, Area, Frame, Id, Label, Layout, Order, RichText, Stroke, Ui, vec2,
};
use std::time::Duration;

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};

/// Semantic tone of a transient notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    /// General status.
    Info,
    /// A successful operation.
    Success,
    /// Attention needed.
    Warning,
    /// Operation failed.
    Error,
}

/// Host-owned transient notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// Stable unique notification ID.
    pub id: u64,
    /// Visible notification heading.
    pub title: String,
    /// Optional descriptive detail.
    pub detail: String,
    /// Semantic status.
    pub tone: ToastTone,
    /// Expiry in the host's monotonic milliseconds, or persistent until dismissal.
    pub expires_at_ms: Option<u64>,
}

/// Expiry and dismissal activity for the current update.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ToastUpdate {
    /// Notifications that expired.
    pub expired: Vec<u64>,
    /// Notifications directly dismissed by the user.
    pub dismissed: Vec<u64>,
}

/// Shows a scrollable bottom-right notification stack.
///
/// The caller provides monotonic milliseconds, making expiry deterministic
/// and testable. Messages at or beyond expiry are removed before rendering.
/// Persistent messages remain until dismissed.
pub fn toast_stack(ui: &mut Ui, id: Id, toasts: &mut Vec<Toast>, now_ms: u64) -> ToastUpdate {
    let mut update = ToastUpdate::default();
    toasts.retain(|toast| {
        if toast.expires_at_ms.is_some_and(|expiry| expiry <= now_ms) {
            update.expired.push(toast.id);
            false
        } else {
            true
        }
    });
    if toasts.is_empty() {
        return update;
    }
    let style = ui.style().clone();
    Area::new(id)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -42.0))
        .order(Order::Foreground)
        .movable(false)
        .show(ui.ctx(), |ui| {
            ui.set_style(style);
            ui.set_width(
                ui.ctx()
                    .content_rect()
                    .width()
                    .mul_add(0.72, 0.0)
                    .clamp(140.0, 310.0),
            );
            eframe::egui::ScrollArea::vertical()
                .max_height(ui.ctx().content_rect().height().mul_add(0.6, 0.0))
                .show(ui, |ui| {
                    for toast in toasts.iter() {
                        ui.push_id(toast.id, |ui| {
                            let visuals = ui.visuals();
                            let color = match toast.tone {
                                ToastTone::Info => visuals.hyperlink_color,
                                ToastTone::Success => {
                                    WorkbenchPalette::for_theme(if visuals.dark_mode {
                                        WorkbenchTheme::Dark
                                    } else {
                                        WorkbenchTheme::Light
                                    })
                                    .success
                                }
                                ToastTone::Warning => visuals.warn_fg_color,
                                ToastTone::Error => visuals.error_fg_color,
                            };
                            Frame::new()
                                .fill(visuals.window_fill)
                                .stroke(Stroke::new(1.0, color))
                                .corner_radius(8)
                                .inner_margin(10)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            Label::new(RichText::new(&toast.title).strong())
                                                .truncate(),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if ui.small_button("Dismiss").clicked() {
                                                    update.dismissed.push(toast.id);
                                                }
                                            },
                                        );
                                    });
                                    if !toast.detail.is_empty() {
                                        ui.add(
                                            Label::new(RichText::new(&toast.detail).small().weak())
                                                .wrap(),
                                        );
                                    }
                                });
                        });
                    }
                });
        });
    toasts.retain(|toast| !update.dismissed.contains(&toast.id));
    if let Some(expiry) = toasts.iter().filter_map(|toast| toast.expires_at_ms).min() {
        ui.ctx()
            .request_repaint_after(Duration::from_millis(expiry.saturating_sub(now_ms)));
    }
    update
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn expires_timed_toast_once_and_preserves_persistent_toast() {
        let mut toasts = vec![
            Toast {
                id: 1,
                title: "Done".into(),
                detail: String::new(),
                tone: ToastTone::Success,
                expires_at_ms: Some(10),
            },
            Toast {
                id: 2,
                title: "Keep".into(),
                detail: String::new(),
                tone: ToastTone::Info,
                expires_at_ms: None,
            },
        ];
        let ctx = Context::default();
        for (time, expired) in [(9, vec![]), (10, vec![1]), (11, vec![])] {
            ctx.run_ui(RawInput::default(), |ui| {
                assert_eq!(
                    toast_stack(ui, Id::unique("toasts"), &mut toasts, time).expired,
                    expired
                );
            })
            .textures_delta
            .clear();
        }
        assert_eq!(toasts.iter().map(|toast| toast.id).collect::<Vec<_>>(), [2]);
    }
}

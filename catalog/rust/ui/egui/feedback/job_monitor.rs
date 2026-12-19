//! A live, cancellable view of a short background queue.

use std::{fmt::Display, hash::Hash, time::Duration};

use crate::empty_state::empty_state;
pub use crate::job_board::{JobBoard, WorkStatus};
use crate::progress_track::progress_track;
use crate::status_badge::{StatusTone, status_badge};
use eframe::egui::{Align, Label, Layout, RichText, Ui};

/// Draws retained jobs in key order. Returns the withdrawn input only when
/// cancellation wins the race with the worker. Running jobs cannot be cancelled.
///
/// Use a stable UI scope per board and a bounded display history. Supply short
/// titles, progress as a percentage and user-facing result and error text.
/// Each row observes its own snapshot. No callback should block the UI thread.
pub fn job_monitor<K, T, P, R, E>(
    ui: &mut Ui,
    board: &JobBoard<K, T, P, R, E>,
    title: impl Fn(&K) -> String,
    percent: impl Fn(&P) -> u8,
) -> Option<T>
where
    K: Ord + Hash + std::fmt::Debug,
    T: Send + 'static,
    P: Send + Sync + 'static,
    R: Display + Send + Sync + 'static,
    E: Display + Send + Sync + 'static,
{
    let mut rows = board.iter().peekable();
    if rows.peek().is_none() {
        empty_state(ui, "No jobs", "Submitted work will appear here.", None);
        return None;
    }
    let mut busy = false;
    let mut withdrawn = None;
    for (key, snapshot) in rows {
        let status = snapshot.as_ref();
        let (state, tone) = match status {
            WorkStatus::Queued => ("Queued", StatusTone::Neutral),
            WorkStatus::Running(_) => ("Running", StatusTone::Info),
            WorkStatus::Succeeded(_) => ("Complete", StatusTone::Success),
            WorkStatus::Failed(_) => ("Failed", StatusTone::Error),
            WorkStatus::Cancelled => ("Cancelled", StatusTone::Neutral),
            WorkStatus::Interrupted => ("Interrupted", StatusTone::Warning),
        };
        busy |= matches!(status, WorkStatus::Queued | WorkStatus::Running(_));
        ui.push_id(key, |ui| {
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(
                eframe::egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if matches!(status, WorkStatus::Queued)
                        && withdrawn.is_none()
                        && ui.button("Cancel").clicked()
                    {
                        withdrawn = board.cancel(key);
                    }
                    ui.allocate_ui_with_layout(
                        eframe::egui::vec2(112.0, ui.spacing().interact_size.y),
                        Layout::left_to_right(Align::Center),
                        |ui| status_badge(ui, state, tone),
                    );
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let name = title(key);
                        ui.add(Label::new(RichText::new(&name).strong()).truncate())
                            .on_hover_text(name);
                    });
                },
            );
            match status {
                WorkStatus::Running(Some(value)) => {
                    progress_track(ui, "Progress", percent(value));
                }
                WorkStatus::Succeeded(output) => {
                    ui.weak(output.to_string());
                }
                WorkStatus::Failed(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                }
                _ => {}
            }
            ui.add_space(4.0);
            ui.separator();
        });
    }
    if busy {
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
    withdrawn
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{
        Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, vec2,
    };
    use std::{num::NonZeroUsize, sync::mpsc};

    type Exports = JobBoard<u64, &'static str, u8, &'static str, &'static str>;

    fn draw(
        context: &Context,
        board: &Exports,
        width: f32,
        events: Vec<Event>,
    ) -> (Option<&'static str>, Vec<(String, Pos2)>) {
        let mut cancelled = None;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 700.0))),
            events,
            ..RawInput::default()
        };
        let mut output = context.run_ui(input, |ui| {
            let result = job_monitor(ui, board, |id| format!("Export {id}"), |progress| *progress);
            cancelled = cancelled.or(result);
            assert!(ui.min_rect().right() <= width + 1.0);
        });
        output.textures_delta.clear();
        let labels = output
            .shapes
            .iter()
            .filter_map(|shape| {
                let Shape::Text(text) = &shape.shape else {
                    return None;
                };
                let center = Rect::from_min_size(text.pos, text.galley.size()).center();
                shape
                    .clip_rect
                    .contains(center)
                    .then(|| (text.galley.text().to_owned(), center))
            })
            .collect();
        (cancelled, labels)
    }

    #[test]
    fn empty_board_has_no_cancel_action() {
        let board = Exports::start(NonZeroUsize::MIN, |file, _| Ok(file)).unwrap();
        let (_, labels) = draw(&Context::default(), &board, 400.0, vec![]);
        assert!(labels.iter().any(|(text, _)| text == "No jobs"));
        assert!(!labels.iter().any(|(text, _)| text == "Cancel"));
        board.shutdown().unwrap();
    }

    #[test]
    fn only_waiting_rows_can_cancel_while_an_export_is_stalled() {
        let (started, active) = mpsc::channel();
        let (resume, pause) = mpsc::channel();
        let wait = Duration::from_secs(5);
        let mut board = Exports::start(
            NonZeroUsize::new(4).unwrap(),
            move |file, report| match file {
                "broken" => Err("Missing input"),
                "active" => {
                    report(38);
                    started.send(()).unwrap();
                    pause.recv_timeout(wait).unwrap();
                    Ok(file)
                }
                _ => Ok(file),
            },
        )
        .unwrap();
        for (key, input) in [
            (1, "first.wav"),
            (2, "broken"),
            (3, "active"),
            (4, "waiting"),
        ] {
            board.submit(key, input).unwrap();
        }
        active.recv_timeout(wait).unwrap();
        let context = Context::default();
        for width in [1000.0, 400.0] {
            let (_, labels) = draw(&context, &board, width, vec![]);
            for expected in [
                "Export 1",
                "Complete",
                "first.wav",
                "Failed",
                "Missing input",
                "38%",
                "Running",
                "Queued",
                "Cancel",
            ] {
                assert!(
                    labels.iter().any(|(text, _)| text == expected),
                    "Missing {expected} at {width}: {labels:?}"
                );
            }
            assert_eq!(
                labels.iter().filter(|(text, _)| text == "Cancel").count(),
                1
            );
        }
        let (_, labels) = draw(&context, &board, 400.0, vec![]);
        let position = labels.iter().find(|(text, _)| text == "Cancel").unwrap().1;
        for pressed in [true, false] {
            let events = vec![
                Event::PointerMoved(position),
                Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ];
            let (withdrawn, _) = draw(&context, &board, 400.0, events);
            assert_eq!(withdrawn, (!pressed).then_some("waiting"));
        }
        let (_, labels) = draw(&context, &board, 400.0, vec![]);
        assert!(labels.iter().any(|(text, _)| text == "Cancelled"));
        assert!(!labels.iter().any(|(text, _)| text == "Cancel"));
        resume.send(()).unwrap();
        board.shutdown().unwrap();
    }
}

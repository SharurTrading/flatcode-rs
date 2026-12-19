//! Native window controls, a drag region and a single row of application actions.

use eframe::egui::{Align, Layout, Sense, Ui, ViewportBuilder, ViewportCommand};

/// Start a desktop viewport with native decorations. Supply the application name
/// to eframe for the OS. macOS lets the content share the native title bar.
#[must_use]
pub fn desktop_viewport() -> ViewportBuilder {
    let viewport = ViewportBuilder::default().with_decorations(true);
    if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_titlebar_buttons_shown(true)
    } else {
        viewport.with_title("")
    }
}

/// Lay out actions from the right edge of a top panel. Keep buttons compact
/// and put the primary action first. Only empty space starts a window drag.
pub fn window_actions<R>(ui: &mut Ui, actions: impl FnOnce(&mut Ui) -> R) -> R {
    let mut bounds = ui.available_rect_before_wrap();
    if cfg!(target_os = "macos") && !ui.input(|input| input.viewport().fullscreen == Some(true)) {
        bounds.min.x = bounds.min.x.max(80.0);
    }
    ui.scope_builder(
        eframe::egui::UiBuilder::new()
            .max_rect(bounds)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            let result = actions(ui);
            let free = ui.available_rect_before_wrap();
            if free.is_positive() && ui.allocate_rect(free, Sense::drag()).drag_started() {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
            result
        },
    )
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{
        Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2,
    };

    #[test]
    fn native_controls_remain_available_without_a_window_caption() {
        let viewport = desktop_viewport();
        assert_eq!(viewport.decorations, Some(true));
        if cfg!(target_os = "macos") {
            assert_eq!(viewport.fullsize_content_view, Some(true));
            assert_eq!(viewport.titlebar_buttons_shown, Some(true));
            assert_eq!(viewport.title_shown, Some(false));
            assert_eq!(viewport.titlebar_shown, Some(false));
        } else {
            assert_eq!(viewport.title.as_deref(), Some(""));
        }
    }

    #[test]
    fn only_the_space_beside_the_action_starts_a_drag() {
        let context = Context::default();
        let mut button = Rect::NOTHING;
        let mut draw = |events| {
            let mut frame = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(520.0, 44.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    button = window_actions(ui, |ui| ui.button("Save").rect);
                },
            );
            let drag = frame.viewport_output.values().any(|view| {
                view.commands
                    .iter()
                    .any(|command| matches!(command, ViewportCommand::StartDrag))
            });
            frame.textures_delta.clear();
            (button, drag)
        };
        let (save, _) = draw(vec![]);
        assert!(save.left() > 400.0 && save.right() <= 520.0);
        for (start, expected) in [(save.center(), false), (pos2(180.0, 22.0), true)] {
            let press = |pressed| Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let (_, on_press) = draw(vec![Event::PointerMoved(start), press(true)]);
            let (_, on_move) = draw(vec![Event::PointerMoved(start + vec2(16.0, 0.0))]);
            assert_eq!(on_press || on_move, expected);
            draw(vec![press(false)]);
        }
    }
}

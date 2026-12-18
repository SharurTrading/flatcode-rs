//! Lightweight, resolution-independent line icons for desktop chrome.

use eframe::egui::{
    Button, Color32, Pos2, Rect, Response, Role, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

/// Stock symbols used in the workbench.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchIcon {
    /// A dashboard composed of four tiles.
    Dashboard,
    /// A folder.
    Folder,
    /// A document.
    Document,
    /// A command search.
    Search,
    /// A development terminal.
    Terminal,
    /// A clock.
    History,
    /// A gear-like settings symbol.
    Settings,
    /// Left sidebar.
    Sidebar,
    /// Right inspector.
    Inspector,
    /// Light mode.
    Sun,
    /// Dark mode.
    Moon,
    /// Close action.
    Close,
}

/// Draws a line icon within the supplied rectangle.
pub fn paint_workbench_icon(ui: &Ui, rect: Rect, icon: WorkbenchIcon, color: Color32) {
    let painter = ui.painter();
    let p = |x, y| rect.lerp_inside(vec2(x, y));
    let line = |a: Pos2, b: Pos2| painter.line_segment([a, b], Stroke::new(1.5, color));
    let outline = |a: Pos2, b: Pos2| {
        painter.rect_stroke(
            Rect::from_two_pos(a, b),
            1.5,
            Stroke::new(1.5, color),
            StrokeKind::Inside,
        )
    };
    let circle =
        |center: Pos2, radius: f32| painter.circle_stroke(center, radius, Stroke::new(1.5, color));
    match icon {
        WorkbenchIcon::Dashboard => {
            for (x, y, right, bottom) in [
                (0.1, 0.1, 0.44, 0.44),
                (0.56, 0.1, 0.9, 0.44),
                (0.1, 0.56, 0.44, 0.9),
                (0.56, 0.56, 0.9, 0.9),
            ] {
                outline(p(x, y), p(right, bottom));
            }
        }
        WorkbenchIcon::Folder => {
            line(p(0.1, 0.25), p(0.42, 0.25));
            line(p(0.42, 0.25), p(0.55, 0.4));
            outline(p(0.1, 0.4), p(0.9, 0.85));
            line(p(0.1, 0.25), p(0.1, 0.4));
        }
        WorkbenchIcon::Document => {
            outline(p(0.22, 0.1), p(0.78, 0.9));
            line(p(0.35, 0.42), p(0.65, 0.42));
            line(p(0.35, 0.59), p(0.65, 0.59));
            line(p(0.35, 0.76), p(0.55, 0.76));
        }
        WorkbenchIcon::Search => {
            circle(p(0.41, 0.41), rect.width().mul_add(0.30, 0.0));
            line(p(0.63, 0.63), p(0.9, 0.9));
        }
        WorkbenchIcon::Terminal => {
            outline(p(0.08, 0.17), p(0.92, 0.83));
            line(p(0.25, 0.37), p(0.42, 0.5));
            line(p(0.42, 0.5), p(0.25, 0.63));
            line(p(0.52, 0.64), p(0.75, 0.64));
        }
        WorkbenchIcon::History => {
            circle(p(0.5, 0.5), rect.width().mul_add(0.38, 0.0));
            line(p(0.5, 0.28), p(0.5, 0.52));
            line(p(0.5, 0.52), p(0.67, 0.62));
        }
        WorkbenchIcon::Settings | WorkbenchIcon::Sun => {
            let size = rect.width();
            circle(p(0.5, 0.5), size.mul_add(0.22, 0.0));
            for (a, b) in [
                (p(0.5, 0.1), p(0.5, 0.18)),
                (p(0.5, 0.82), p(0.5, 0.9)),
                (p(0.1, 0.5), p(0.18, 0.5)),
                (p(0.82, 0.5), p(0.9, 0.5)),
                (p(0.22, 0.22), p(0.29, 0.29)),
                (p(0.71, 0.71), p(0.78, 0.78)),
                (p(0.22, 0.78), p(0.29, 0.71)),
                (p(0.71, 0.29), p(0.78, 0.22)),
            ] {
                line(a, b);
            }
        }
        WorkbenchIcon::Sidebar | WorkbenchIcon::Inspector => {
            outline(p(0.08, 0.13), p(0.92, 0.87));
            let x = if icon == WorkbenchIcon::Sidebar {
                0.37
            } else {
                0.63
            };
            line(p(x, 0.13), p(x, 0.87));
        }
        WorkbenchIcon::Moon => {
            painter.add(eframe::egui::Shape::line(
                vec![
                    p(0.74, 0.13),
                    p(0.48, 0.12),
                    p(0.23, 0.28),
                    p(0.13, 0.50),
                    p(0.20, 0.73),
                    p(0.38, 0.87),
                    p(0.61, 0.89),
                    p(0.84, 0.75),
                    p(0.57, 0.68),
                    p(0.45, 0.48),
                    p(0.52, 0.27),
                    p(0.74, 0.13),
                ],
                Stroke::new(1.5, color),
            ));
        }
        WorkbenchIcon::Close => {
            line(p(0.23, 0.23), p(0.77, 0.77));
            line(p(0.77, 0.23), p(0.23, 0.77));
        }
    }
}

/// Shows a keyboard-focusable square icon button with an accessible label and tooltip.
pub fn workbench_icon_button(
    ui: &mut Ui,
    icon: WorkbenchIcon,
    label: &str,
    selected: bool,
) -> Response {
    let response = ui.add(
        Button::new("")
            .min_size(vec2(30.0, 28.0))
            .selected(selected)
            .frame_when_inactive(false),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let color = if response.has_focus() || selected {
        ui.visuals().selection.stroke.color
    } else {
        ui.style().interact(&response).fg_stroke.color
    };
    paint_workbench_icon(
        ui,
        Rect::from_center_size(response.rect.center(), vec2(16.0, 16.0)),
        icon,
        color,
    );
    response.on_hover_text(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn every_icon_renders_a_clickable_button_with_minimum_width() {
        for icon in [
            WorkbenchIcon::Dashboard,
            WorkbenchIcon::Folder,
            WorkbenchIcon::Document,
            WorkbenchIcon::Search,
            WorkbenchIcon::Terminal,
            WorkbenchIcon::History,
            WorkbenchIcon::Settings,
            WorkbenchIcon::Sidebar,
            WorkbenchIcon::Inspector,
            WorkbenchIcon::Sun,
            WorkbenchIcon::Moon,
            WorkbenchIcon::Close,
        ] {
            let mut output = Context::default().run_ui(RawInput::default(), |ui| {
                let response = workbench_icon_button(ui, icon, "Open", true);
                assert!(response.sense.senses_click());
                assert!(response.rect.width() >= 30.0);
            });
            output.textures_delta.clear();
            assert!(output.shapes.len() >= 2);
        }
    }
}

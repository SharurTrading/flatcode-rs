use eframe::egui::{
    Atom, Button, Color32, Painter, Rect, Response, RichText, Shape, Stroke, StrokeKind,
    TextWrapMode, Ui, Vec2, Widget, pos2, vec2,
};

use crate::chrome::{ACCENT, INK, LINE, RED, SURFACE};

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Add,
    Pause,
    Play,
    Stop,
    Cancel,
    Queue,
}

impl Icon {
    pub(super) fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let point = |x, y| rect.lerp_inside(pos2(x, y).to_vec2());
        let stroke = Stroke::new(1.5, color);
        let line = |from, to| {
            painter.line_segment([from, to], stroke);
        };
        match self {
            Self::Add => {
                line(point(0.2, 0.5), point(0.8, 0.5));
                line(point(0.5, 0.2), point(0.5, 0.8));
            }
            Self::Pause => {
                painter.rect_filled(
                    Rect::from_min_max(point(0.25, 0.16), point(0.4, 0.84)),
                    1,
                    color,
                );
                painter.rect_filled(
                    Rect::from_min_max(point(0.6, 0.16), point(0.75, 0.84)),
                    1,
                    color,
                );
            }
            Self::Play => {
                painter.add(Shape::convex_polygon(
                    vec![point(0.28, 0.14), point(0.82, 0.5), point(0.28, 0.86)],
                    color,
                    Stroke::NONE,
                ));
            }
            Self::Stop => {
                painter.rect_stroke(
                    Rect::from_min_max(point(0.19, 0.19), point(0.81, 0.81)),
                    2,
                    stroke,
                    StrokeKind::Inside,
                );
            }
            Self::Cancel => {
                line(point(0.23, 0.23), point(0.77, 0.77));
                line(point(0.77, 0.23), point(0.23, 0.77));
            }
            Self::Queue => {
                for y in [0.24, 0.5, 0.76] {
                    painter.circle_filled(point(0.18, y), 1.6, color);
                    line(point(0.36, y), point(0.86, y));
                }
            }
        }
    }

    fn atom(self) -> Atom<'static> {
        Atom::paint(Vec2::splat(15.0), move |ui, args| {
            self.paint(ui.painter(), args.rect, args.fallback_text_color);
        })
    }
}

#[derive(Clone, Copy)]
pub(super) enum ActionKind {
    Neutral,
    Primary,
    Destructive,
}

impl ActionKind {
    fn apply(self, ui: &mut Ui) {
        let (foreground, idle, hovered, pressed, border) = match self {
            Self::Neutral => (
                INK,
                SURFACE,
                Color32::from_rgb(240, 242, 247),
                Color32::from_rgb(230, 233, 243),
                LINE,
            ),
            Self::Primary => (
                Color32::WHITE,
                ACCENT,
                Color32::from_rgb(69, 75, 167),
                Color32::from_rgb(58, 64, 151),
                ACCENT,
            ),
            Self::Destructive => (
                RED,
                SURFACE,
                Color32::from_rgb(254, 241, 241),
                Color32::from_rgb(250, 226, 226),
                LINE,
            ),
        };
        let visuals = ui.visuals_mut();
        visuals.override_text_color = None;
        for (state, fill, outline) in [
            (&mut visuals.widgets.inactive, idle, border),
            (&mut visuals.widgets.hovered, hovered, border),
            (&mut visuals.widgets.active, pressed, ACCENT),
        ] {
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, outline);
            state.fg_stroke = Stroke::new(1.0, foreground);
            state.corner_radius = 6.into();
            state.expansion = 0.0;
        }
    }
}

pub(super) struct ActionButton<'a> {
    label: &'a str,
    icon: Icon,
    kind: ActionKind,
    full_width: bool,
}

impl<'a> ActionButton<'a> {
    pub(super) fn new(label: &'a str, icon: Icon, kind: ActionKind) -> Self {
        Self {
            label,
            icon,
            kind,
            full_width: false,
        }
    }

    pub(super) fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
}

impl Widget for ActionButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            self.kind.apply(ui);
            let size = if self.full_width {
                vec2(ui.available_width(), 34.0)
            } else {
                vec2(0.0, 28.0)
            };
            let spacing = &mut ui.style_mut().spacing;
            spacing.interact_size.y = size.y;
            spacing.button_padding = vec2(9.0, 5.0);
            let label = RichText::new(self.label).size(13.0);
            let button = if self.full_width {
                Button::new((Atom::grow(), self.icon.atom(), label, Atom::grow()))
            } else {
                Button::new((self.icon.atom(), label))
            };
            let response = ui.add(
                button
                    .gap(6.0)
                    .min_size(size)
                    .wrap_mode(TextWrapMode::Extend),
            );
            if response.has_focus() && response.enabled() {
                ui.painter().rect_stroke(
                    response.rect.expand(2.0),
                    8,
                    Stroke::new(1.5, ACCENT),
                    StrokeKind::Outside,
                );
            }
            response
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{self, Event, Key, Modifiers};

    use super::*;

    fn key_press(key: Key) -> egui::RawInput {
        egui::RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn focused_action_activates_with_enter() {
        let context = egui::Context::default();
        let mut id = None;
        let mut draw = |ui: &mut Ui| {
            let response = ui.add(ActionButton::new("Pause", Icon::Pause, ActionKind::Neutral));
            id = Some(response.id);
        };
        context
            .run_ui(egui::RawInput::default(), &mut draw)
            .textures_delta
            .clear();
        context.memory_mut(|memory| memory.request_focus(id.expect("button ID")));
        context
            .run_ui(key_press(Key::Enter), |ui| {
                let response = ui.add(ActionButton::new("Pause", Icon::Pause, ActionKind::Neutral));
                assert!(response.has_focus());
                assert!(response.clicked());
            })
            .textures_delta
            .clear();
    }

    #[test]
    fn disabled_action_cannot_activate_with_enter() {
        let context = egui::Context::default();
        let mut id = None;
        context
            .run_ui(egui::RawInput::default(), |ui| {
                let response = ui.add(ActionButton::new(
                    "Stop",
                    Icon::Stop,
                    ActionKind::Destructive,
                ));
                id = Some(response.id);
            })
            .textures_delta
            .clear();
        context.memory_mut(|memory| memory.request_focus(id.expect("button ID")));
        context
            .run_ui(key_press(Key::Enter), |ui| {
                let response = ui.add_enabled(
                    false,
                    ActionButton::new("Stop", Icon::Stop, ActionKind::Destructive),
                );
                assert_eq!(Some(response.id), id);
                assert!(!response.enabled());
                assert!(!response.clicked());
            })
            .textures_delta
            .clear();
    }
}

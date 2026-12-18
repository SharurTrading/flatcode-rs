use eframe::egui::{
    self, Align, Color32, Direction, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Ui,
    Vec2, ViewportBuilder, ViewportCommand, pos2,
};

pub(super) const BACKGROUND: Color32 = Color32::from_rgb(246, 247, 250);
pub(super) const SURFACE: Color32 = Color32::from_rgb(255, 255, 255);
pub(super) const INK: Color32 = Color32::from_rgb(30, 35, 47);
pub(super) const MUTED: Color32 = Color32::from_rgb(100, 107, 122);
pub(super) const LINE: Color32 = Color32::from_rgb(221, 225, 233);
pub(super) const ACCENT: Color32 = Color32::from_rgb(80, 88, 182);
pub(super) const ACCENT_LIGHT: Color32 = Color32::from_rgb(235, 238, 252);
pub(super) const GREEN: Color32 = Color32::from_rgb(35, 111, 81);
pub(super) const RED: Color32 = Color32::from_rgb(164, 56, 61);

const TOOLBAR_HEIGHT: f32 = 48.0;

pub(super) fn viewport() -> ViewportBuilder {
    let builder = ViewportBuilder::default()
        .with_inner_size([1180.0, 780.0])
        .with_min_inner_size([1000.0, 690.0])
        .with_resizable(true)
        .with_decorations(true);
    if cfg!(target_os = "macos") {
        builder
            .with_fullsize_content_view(true)
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_titlebar_buttons_shown(true)
    } else {
        builder
    }
}

pub(super) fn toolbar(ui: &mut Ui, brand: &str, label: &str, right: impl FnOnce(&mut Ui)) {
    let panel = egui::Panel::top("workspace_header")
        .resizable(false)
        .show_separator_line(false)
        .exact_size(TOOLBAR_HEIGHT)
        .frame(
            Frame::new()
                .fill(SURFACE)
                .inner_margin(Margin::symmetric(16, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if cfg!(target_os = "macos") {
                    // The actual macOS controls occupy this portion of the full-size titlebar.
                    ui.add_space(68.0);
                }
                brand_mark(ui);
                ui.label(RichText::new(brand).size(16.0).strong().color(INK));
                ui.separator();
                ui.label(RichText::new(label).size(13.0).color(MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    right(ui);
                    let rect = ui.available_rect_before_wrap();
                    let drag = ui.allocate_rect(rect, Sense::drag());
                    if drag.drag_started() {
                        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                });
            });
        });
    let rect = panel.response.rect;
    ui.painter()
        .hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, LINE));
}

fn brand_mark(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
    let point = |x, y| rect.lerp_inside(pos2(x, y).to_vec2());
    ui.painter().rect_filled(rect, 6, ACCENT);
    for (top, bottom, right) in [(0.25, 0.35, 0.76), (0.45, 0.55, 0.64), (0.65, 0.75, 0.48)] {
        ui.painter().rect_filled(
            Rect::from_min_max(point(0.25, top), point(right, bottom)),
            1,
            Color32::WHITE,
        );
    }
}

pub(super) fn status(ui: &mut Ui, label: &str, color: Color32) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 16.0;
        let right_to_left = ui.layout().main_dir() == Direction::RightToLeft;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let dot = |ui: &mut Ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 3.5, color);
            };
            let label = RichText::new(label).size(12.0).color(color);
            if right_to_left {
                ui.label(label);
                dot(ui);
            } else {
                dot(ui);
                ui.label(label);
            }
        });
    });
}

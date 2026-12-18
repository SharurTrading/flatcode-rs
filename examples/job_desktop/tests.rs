//! Client regression tests using headless egui passes.

use std::{num::NonZeroUsize, sync::Arc};

use eframe::egui;

use crate::{app::DesktopApp, service::Service, view};

#[test]
fn invalid_form_keeps_input_and_does_not_submit() {
    let capacity = NonZeroUsize::MIN;
    let service = Arc::new(Service::start(capacity).expect("start service"));
    let mut app = DesktopApp::new(Arc::clone(&service), capacity);
    app.form.id = "invalid".into();
    app.submit(0);
    assert_eq!(app.form.id, "invalid");
    assert_eq!(app.awaiting_replies(), 0);
    assert!(app.feedback.as_ref().is_some_and(|notice| notice.warning));
    app.form.id = "1".into();
    app.form.delay_ms = u64::MAX.to_string();
    app.submit(1);
    assert_eq!(app.form.delay_ms, u64::MAX.to_string());
    assert_eq!(app.awaiting_replies(), 0);
    assert!(app.feedback.as_ref().is_some_and(|notice| notice.warning));
    drop(app);
    let report = Arc::into_inner(service)
        .expect("own service")
        .shutdown()
        .expect("shutdown");
    assert!(report.jobs.is_empty());
}

#[test]
fn headless_form_accepts_keyboard_input() {
    let capacity = NonZeroUsize::MIN;
    let service = Arc::new(Service::start(capacity).expect("start service"));
    let mut app = DesktopApp::new(Arc::clone(&service), capacity);
    app.form.id.clear();
    let context = egui::Context::default();
    view::configure(&context);
    let frame = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1180.0, 780.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(frame.clone(), |ui| app.view(ui, 0));
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("job-id")));
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Text("42".into())],
            ..frame
        },
        |ui| app.view(ui, 0),
    );
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
    assert_eq!(app.form.id, "42");
    drop(app);
    Arc::into_inner(service)
        .expect("own service")
        .shutdown()
        .expect("shutdown");
}

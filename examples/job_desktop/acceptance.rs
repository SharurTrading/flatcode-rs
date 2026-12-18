//! Exercise the desktop against the live service, with no display server.

use std::{num::NonZeroUsize, sync::Arc, time::Duration};

use eframe::egui;

use super::{
    app::{DesktopApp, JobFilter},
    runner::JobState,
    service::{Command, Reply, Service},
};

fn eventually(app: &mut DesktopApp, ready: impl Fn(&DesktopApp) -> bool) {
    for _ in 0..500 {
        app.poll();
        if ready(app) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("service did not reach expected state: {:?}", app.snapshot);
}

fn submit(app: &mut DesktopApp, id: u64) {
    app.form.id = id.to_string();
    app.form.delay_ms = "0".into();
    app.submit(1_000);
}

fn frames(app: &mut DesktopApp) {
    let context = egui::Context::default();
    for _ in 0..2 {
        let mut output = context.run_ui(egui::RawInput::default(), |ui| app.view(ui, 1_000));
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }
}

#[test]
fn completion_and_progress_are_correlated_and_late_reports_are_rejected() {
    let capacity = NonZeroUsize::MIN;
    let service = Arc::new(Service::start(capacity).expect("start service"));
    let mut app = DesktopApp::new(Arc::clone(&service), capacity);
    submit(&mut app, 71);
    eventually(&mut app, |app| {
        app.snapshot
            .jobs
            .get(&71)
            .is_some_and(|job| job.state == JobState::Running && (1..100).contains(&job.progress))
    });
    eventually(&mut app, |app| {
        app.snapshot.jobs[&71].state == JobState::Completed
    });
    let reply = service
        .request(Command::ReportProgress {
            id: 71,
            progress: 30,
        })
        .expect("send late progress")
        .blocking_recv()
        .expect("receive rejection");
    assert!(matches!(
        reply,
        Reply::ProgressReported {
            id: 71,
            result: Err(_)
        }
    ));
    app.poll();
    assert_eq!(app.snapshot.jobs[&71].progress, 100);
    assert_eq!(app.snapshot.jobs[&71].state, JobState::Completed);
    drop(app);
    let report = Arc::into_inner(service)
        .expect("sole owner")
        .shutdown()
        .expect("join");
    assert_eq!(report.jobs[&71], JobState::Completed);
}

#[test]
fn a_full_queue_keeps_controls_live_and_cancellation_survives_a_stale_snapshot() {
    let capacity = NonZeroUsize::MIN;
    let service = Arc::new(Service::start(capacity).expect("start service"));
    let mut app = DesktopApp::new(Arc::clone(&service), capacity);
    app.set_paused(true);
    eventually(&mut app, |app| app.snapshot.paused);
    submit(&mut app, 81);
    eventually(&mut app, |app| {
        app.snapshot
            .jobs
            .get(&81)
            .is_some_and(|job| job.state == JobState::Queued)
    });
    let old = Arc::clone(&app.snapshot);
    submit(&mut app, 82);
    eventually(&mut app, |app| {
        app.snapshot
            .jobs
            .get(&82)
            .is_some_and(|job| job.state == JobState::Pending)
    });
    app.filter = JobFilter::Active;
    app.form.id = "83".into();
    app.form.delay_ms = "250".into();
    frames(&mut app);
    assert_eq!(app.form.id, "83");
    assert_eq!(app.form.delay_ms, "250");
    assert!(matches!(app.filter, JobFilter::Active));
    assert!(app.snapshot.paused);
    app.cancel(81);
    eventually(&mut app, |app| {
        app.snapshot.jobs[&81].state == JobState::Cancelled
    });
    let confirmed = app.snapshot.revision;
    assert_eq!(app.snapshot.cancelled_count(), 1);
    app.apply_snapshot(old);
    assert_eq!(app.snapshot.revision, confirmed);
    assert_eq!(app.snapshot.jobs[&81].state, JobState::Cancelled);
    app.request_shutdown();
    eventually(&mut app, |app| app.snapshot.stopped);
    drop(app);
    let report = Arc::into_inner(service)
        .expect("sole owner")
        .shutdown()
        .expect("join");
    assert_eq!(report.jobs[&81], JobState::Cancelled);
    assert_eq!(report.jobs[&82], JobState::Pending);
    assert_eq!(report.jobs.len(), 2);
    assert_eq!(report.worker_failure, None);
}

#[test]
fn demo_uses_the_live_queue_and_resumes_only_accepted_work() {
    let capacity = super::QUEUE_CAPACITY;
    let service = Arc::new(Service::start(capacity).expect("start service"));
    let mut app = DesktopApp::new(Arc::clone(&service), capacity);
    app.start_demo();
    eventually(&mut app, |app| app.awaiting_replies() == 0);
    assert!(app.snapshot.paused);
    assert_eq!(app.snapshot.jobs[&104].state, JobState::Cancelled);
    assert_eq!(app.snapshot.jobs[&105].state, JobState::Pending);
    for id in 101..=103 {
        assert_eq!(app.snapshot.jobs[&id].state, JobState::Queued);
    }
    frames(&mut app);
    app.set_paused(false);
    eventually(&mut app, |app| {
        app.snapshot.jobs[&101].state == JobState::Completed
    });
    drop(app);
    let report = Arc::into_inner(service)
        .expect("sole owner")
        .shutdown()
        .expect("join");
    assert_eq!(report.jobs[&103], JobState::Completed);
    assert_eq!(report.jobs[&104], JobState::Cancelled);
    assert_eq!(report.jobs[&105], JobState::Pending);
}

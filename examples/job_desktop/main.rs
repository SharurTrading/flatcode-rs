//! Native client for the shared development job service.

mod actions;
mod app;
mod chrome;
#[path = "../job_runner/eligibility.rs"]
mod eligibility;
mod identity;
#[path = "../job_runner/runner.rs"]
pub mod runner;
#[path = "../job_runner/service.rs"]
pub mod service;
#[path = "../job_runner/store.rs"]
mod store;
mod view;

#[cfg(test)]
mod acceptance;
#[cfg(test)]
#[path = "../job_runner/acceptance.rs"]
mod runner_acceptance;
#[cfg(test)]
mod tests;

use std::{
    io::{self, Write},
    num::NonZeroUsize,
    process::ExitCode,
    sync::Arc,
};

use app::DesktopApp;
use identity::WORKSPACE;
use service::Service;

const QUEUE_CAPACITY: NonZeroUsize = NonZeroUsize::MIN.saturating_add(2);

fn main() -> ExitCode {
    let demo = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--demo" => true,
        _ => {
            let _ = writeln!(io::stderr().lock(), "Usage: job_desktop [--demo]");
            return ExitCode::from(2);
        }
    };
    let service = match Service::start(QUEUE_CAPACITY) {
        Ok(service) => Arc::new(service),
        Err(error) => {
            let _ = writeln!(
                io::stderr().lock(),
                "Unable to start job service: {error:?}"
            );
            return ExitCode::FAILURE;
        }
    };
    let app_service = Arc::clone(&service);
    let window = eframe::run_native(
        &format!("{WORKSPACE} · Job queue"),
        eframe::NativeOptions {
            viewport: chrome::viewport(),
            ..Default::default()
        },
        Box::new(move |context| {
            view::configure(&context.egui_ctx);
            let mut app = DesktopApp::new(app_service, QUEUE_CAPACITY);
            if demo {
                app.start_demo();
            }
            Ok(Box::new(app))
        }),
    );
    if let Err(error) = &window {
        let _ = writeln!(io::stderr().lock(), "Desktop window failed: {error}");
    }
    let Ok(service) = Arc::try_unwrap(service) else {
        let _ = writeln!(
            io::stderr().lock(),
            "Desktop did not release the job service"
        );
        return ExitCode::FAILURE;
    };
    match service.shutdown() {
        Ok(report) => {
            let written = writeln!(
                io::stdout().lock(),
                "Jobs: {:?}\nWorker failure: {:?}",
                report.jobs,
                report.worker_failure
            );
            if window.is_ok() && written.is_ok() && report.worker_failure.is_none() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            let _ = writeln!(
                io::stderr().lock(),
                "Job service shutdown failed: {error:?}"
            );
            ExitCode::FAILURE
        }
    }
}

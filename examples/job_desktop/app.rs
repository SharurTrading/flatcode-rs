use std::{num::NonZeroUsize, sync::Arc, time::Duration};

use eframe::egui;
use tokio::sync::oneshot;

use crate::{
    runner::{Dispatch, JobId, JobState, RunnerError},
    service::{Command, Reply, Service, ServiceError, Snapshot},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum JobFilter {
    All,
    Active,
    Completed,
    Cancelled,
    Failed,
}

impl JobFilter {
    pub(super) const ALL: [Self; 5] = [
        Self::All,
        Self::Active,
        Self::Completed,
        Self::Cancelled,
        Self::Failed,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All jobs",
            Self::Active => "Active",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
            Self::Failed => "Failed",
        }
    }

    pub(super) fn matches(self, state: JobState) -> bool {
        match self {
            Self::All => true,
            Self::Active => matches!(
                state,
                JobState::Pending | JobState::Queued | JobState::Running
            ),
            Self::Completed => state == JobState::Completed,
            Self::Cancelled => state == JobState::Cancelled,
            Self::Failed => matches!(state, JobState::Failed | JobState::Aborted),
        }
    }
}

pub(super) struct JobForm {
    pub(super) id: String,
    pub(super) delay_ms: String,
}

pub(super) struct Notice {
    pub(super) message: String,
    pub(super) warning: bool,
}

pub(super) struct DesktopApp {
    service: Arc<Service>,
    pub(super) capacity: NonZeroUsize,
    pub(super) snapshot: Arc<Snapshot>,
    pub(super) form: JobForm,
    pub(super) filter: JobFilter,
    pub(super) selected: Option<JobId>,
    pub(super) feedback: Option<Notice>,
    pub(super) shutdown_requested: bool,
    close_requested: bool,
    replies: Vec<oneshot::Receiver<Reply>>,
}

impl DesktopApp {
    pub(super) fn new(service: Arc<Service>, capacity: NonZeroUsize) -> Self {
        let snapshot = service.snapshot();
        Self {
            service,
            snapshot,
            capacity,
            form: JobForm {
                id: "1".into(),
                delay_ms: "0".into(),
            },
            filter: JobFilter::All,
            selected: None,
            feedback: None,
            shutdown_requested: false,
            close_requested: false,
            replies: Vec::new(),
        }
    }

    pub(super) fn start_demo(&mut self) {
        self.set_paused(true);
        for id in 101..=105 {
            self.form.id = id.to_string();
            self.submit(0);
            if id == 104 {
                self.cancel(id);
            }
        }
    }

    pub(super) fn available(&self) -> bool {
        !self.shutdown_requested && !self.snapshot.stopped
    }

    pub(super) fn awaiting_replies(&self) -> usize {
        self.replies.len()
    }

    pub(super) fn apply_snapshot(&mut self, snapshot: Arc<Snapshot>) {
        if snapshot.revision > self.snapshot.revision {
            self.snapshot = snapshot;
        }
    }

    pub(super) fn poll(&mut self) {
        let mut pending = std::mem::take(&mut self.replies);
        pending.retain_mut(|receiver| match receiver.try_recv() {
            Ok(reply) => {
                self.receive(reply);
                false
            }
            Err(oneshot::error::TryRecvError::Empty) => true,
            Err(oneshot::error::TryRecvError::Closed) => {
                self.notice("The service closed before acknowledging a request.", true);
                self.shutdown_requested = false;
                false
            }
        });
        self.replies = pending;
        self.apply_snapshot(self.service.snapshot());
    }

    pub(super) fn submit(&mut self, now_ms: u64) {
        let Ok(id) = self.form.id.trim().parse::<JobId>() else {
            self.notice("Enter a valid unsigned job ID.", true);
            return;
        };
        let Ok(delay_ms) = self.form.delay_ms.trim().parse::<u64>() else {
            self.notice("Enter a valid delay in milliseconds.", true);
            return;
        };
        let Some(scheduled_at) = now_ms.checked_add(delay_ms) else {
            self.notice("The scheduled instant exceeds the supported range.", true);
            return;
        };
        if self.send(Command::Submit {
            id,
            scheduled_at,
            now: now_ms,
        }) {
            self.notice(format!("Submitting job {id}…"), false);
        }
    }

    pub(super) fn cancel(&mut self, id: JobId) {
        if self.send(Command::Cancel { id }) {
            self.notice(format!("Cancelling job {id}…"), false);
        }
    }

    pub(super) fn dispatch(&mut self, id: JobId, now_ms: u64) {
        if self.send(Command::Dispatch { id, now: now_ms }) {
            self.notice(format!("Dispatching job {id}…"), false);
        }
    }

    pub(super) fn set_paused(&mut self, paused: bool) {
        let command = if paused {
            Command::Pause
        } else {
            Command::Resume
        };
        if self.send(command) {
            self.notice("Waiting for worker acknowledgement…", false);
        }
    }

    pub(super) fn request_shutdown(&mut self) {
        if self.available() && self.send(Command::Shutdown) {
            self.shutdown_requested = true;
            self.notice("Requesting service shutdown…", false);
        }
    }

    fn send(&mut self, command: Command) -> bool {
        match self.service.request(command) {
            Ok(receiver) => {
                self.replies.push(receiver);
                true
            }
            Err(error) => {
                let message = match error {
                    ServiceError::Full => "The service is busy. Try the request again.".into(),
                    ServiceError::Closed => "The service is no longer accepting requests.".into(),
                    error => format!("Service request failed: {error:?}"),
                };
                self.notice(message, true);
                false
            }
        }
    }

    fn receive(&mut self, reply: Reply) {
        match reply {
            Reply::Submitted { id, dispatch } => {
                self.dispatch_notice(id, dispatch);
                if matches!(dispatch, Ok(_) | Err(RunnerError::Full)) {
                    self.selected = Some(id);
                    if let Some(next) = id.checked_add(1) {
                        // Preserve any edits made while the submission was in flight.
                        if self.form.id.trim().parse::<JobId>() == Ok(id) {
                            self.form.id = next.to_string();
                        }
                    }
                }
            }
            Reply::Dispatched { id, result } => self.dispatch_notice(id, result),
            Reply::Cancelled { id, result } => {
                self.outcome_notice(id, result, "cancelled");
            }
            Reply::Paused => self.notice("Worker paused.", false),
            Reply::Resumed => self.notice("Worker resumed.", false),
            Reply::ShuttingDown => self.notice("Intake closed. Draining accepted work…", false),
            Reply::ProgressReported { id, result } => {
                self.outcome_notice(id, result, "progress acknowledged");
            }
        }
    }

    fn dispatch_notice(&mut self, id: JobId, result: Result<Dispatch, RunnerError>) {
        match result {
            Ok(Dispatch::Accepted) => self.notice(format!("Job {id} entered the queue."), false),
            Ok(Dispatch::NotDue) => {
                self.notice(format!("Job {id} is pending its schedule."), false);
            }
            Err(RunnerError::Full) => self.notice(
                format!("Queue full. Job {id} remains pending; dispatch again when space opens."),
                true,
            ),
            Err(error) => self.notice(format!("Job {id}: {error:?}"), true),
        }
    }

    fn outcome_notice(&mut self, id: JobId, result: Result<(), RunnerError>, outcome: &str) {
        if let Err(error) = result {
            self.notice(format!("Job {id}: {error:?}"), true);
        } else {
            self.notice(format!("Job {id}: {outcome}."), false);
        }
    }

    fn notice(&mut self, message: impl Into<String>, warning: bool) {
        self.feedback = Some(Notice {
            message: message.into(),
            warning,
        });
    }
}

impl eframe::App for DesktopApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        if ctx.input(|input| input.viewport().close_requested()) {
            self.close_requested = true;
        }
        if self.close_requested && !self.snapshot.stopped {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request_shutdown();
        }
        if self.close_requested && self.snapshot.stopped {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if !self.snapshot.stopped {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let time = ui.input(|input| input.time);
        let now_ms = Duration::try_from_secs_f64(time)
            .ok()
            .and_then(|time| u64::try_from(time.as_millis()).ok());
        if let Some(now_ms) = now_ms {
            self.view(ui, now_ms);
        } else {
            ui.label("Unable to read the session clock.");
        }
    }
}

use std::{
    io::{self, Write},
    num::NonZeroUsize,
    process::ExitCode,
};

use super::runner::{Dispatch, JobState, Runner, RunnerError, ShutdownReport};

pub(super) fn demo() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_current_thread().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "Runtime error: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run_demo()) {
        Ok(report) => {
            let written = writeln!(
                io::stdout().lock(),
                "Jobs: {:?}\nWorker failure: {:?}",
                report.jobs,
                report.worker_failure
            );
            if written.is_ok() && report.worker_failure.is_none() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "Job runner error: {error:?}");
            ExitCode::FAILURE
        }
    }
}

async fn run_demo() -> Result<ShutdownReport, RunnerError> {
    let runner = Runner::with_progress(NonZeroUsize::MIN, |_, mut progress| async move {
        progress.wait_until_resumed().await?;
        progress.report(50).await
    })?;
    runner.set_paused(true);
    runner.submit(1, 500).await?;
    runner.submit(2, 500).await?;
    if runner.dispatch(1, 499).await? != Dispatch::NotDue
        || runner.state(1).await? != JobState::Pending
    {
        return Err(RunnerError::InvalidState);
    }
    if runner.dispatch(1, 500).await? != Dispatch::Accepted {
        return Err(RunnerError::InvalidState);
    }
    let paused = runner.snapshot().await;
    if runner.worker_finished()
        || paused.get(&1).map(|job| job.state) != Some(JobState::Queued)
        || runner.report_progress(1, 50).await != Err(RunnerError::InvalidState)
    {
        return Err(RunnerError::InvalidState);
    }
    runner.cancel(2).await?;
    runner.set_paused(false);
    let report = runner.shutdown().await;
    if report.jobs.get(&1) != Some(&JobState::Completed)
        || report.jobs.get(&2) != Some(&JobState::Cancelled)
    {
        return Err(RunnerError::InvalidState);
    }
    Ok(report)
}

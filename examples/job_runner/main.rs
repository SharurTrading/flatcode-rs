//! Development fixture for the first Flatcode job-runner pilot.

mod demo;
mod eligibility;
pub mod runner;
pub mod service;
mod store;

#[cfg(test)]
mod acceptance;
#[cfg(test)]
mod service_checks;

use std::{
    env,
    io::{self, BufRead, Write},
    num::NonZeroUsize,
    process::ExitCode,
};

use service::{Command, Service};

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    match arguments.next().as_deref() {
        None if option_env!("CARGO_BIN_NAME") == Some("job_service") => {
            interactive(NonZeroUsize::MIN)
        }
        None => demo::demo(),
        Some("--service") => {
            let capacity = match arguments.next() {
                None => NonZeroUsize::MIN,
                Some(capacity) => match capacity.parse() {
                    Ok(capacity) => capacity,
                    Err(error) => {
                        let _ =
                            writeln!(io::stderr().lock(), "Invalid work queue capacity: {error}");
                        return ExitCode::FAILURE;
                    }
                },
            };
            if arguments.next().is_some() {
                let _ = writeln!(
                    io::stderr().lock(),
                    "Usage: job_runner [--service [capacity]]"
                );
                return ExitCode::FAILURE;
            }
            interactive(capacity)
        }
        Some(_) => {
            let _ = writeln!(
                io::stderr().lock(),
                "Usage: job_runner [--service [capacity]]"
            );
            ExitCode::FAILURE
        }
    }
}

fn interactive(capacity: NonZeroUsize) -> ExitCode {
    run_service(capacity, io::stdin().lock(), io::stdout().lock()).unwrap_or_else(|error| {
        let _ = writeln!(io::stderr().lock(), "Service I/O error: {error}");
        ExitCode::FAILURE
    })
}

enum Input {
    Request(Command),
    Status,
    Help,
}

#[derive(Debug)]
enum InputError {
    Syntax,
    Number,
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, InputError> {
    text.parse().map_err(|_| InputError::Number)
}

fn parse_input(line: &str) -> Result<Input, InputError> {
    let words: Vec<_> = line.split_whitespace().collect();
    let command = match words.as_slice() {
        ["submit", id, scheduled_at, now] => Command::Submit {
            id: number(id)?,
            scheduled_at: number(scheduled_at)?,
            now: number(now)?,
        },
        ["dispatch", id, now] => Command::Dispatch {
            id: number(id)?,
            now: number(now)?,
        },
        ["cancel", id] => Command::Cancel { id: number(id)? },
        ["progress", id, progress] => Command::ReportProgress {
            id: number(id)?,
            progress: number(progress)?,
        },
        ["pause"] => Command::Pause,
        ["resume"] => Command::Resume,
        ["shutdown"] => Command::Shutdown,
        ["status"] => return Ok(Input::Status),
        ["help"] => return Ok(Input::Help),
        _ => return Err(InputError::Syntax),
    };
    Ok(Input::Request(command))
}

const COMMANDS: &str = "submit ID SCHEDULED_MS NOW_MS | dispatch ID NOW_MS | cancel ID | progress ID PERCENT | pause | resume | status | shutdown";

fn run_service(
    capacity: NonZeroUsize,
    input: impl BufRead,
    mut output: impl Write,
) -> io::Result<ExitCode> {
    let service = match Service::start(capacity) {
        Ok(service) => service,
        Err(error) => {
            writeln!(output, "Service error: {error:?}")?;
            return Ok(ExitCode::FAILURE);
        }
    };
    let session = service_session(&service, input, &mut output);
    let report = service.shutdown();
    session?;
    match report {
        Ok(report) => {
            writeln!(output, "{report:?}")?;
            output.flush()?;
            Ok(if report.worker_failure.is_none() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Err(error) => {
            writeln!(output, "Service error: {error:?}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

fn service_session(
    service: &Service,
    input: impl BufRead,
    output: &mut impl Write,
) -> io::Result<()> {
    writeln!(output, "{COMMANDS}")?;
    output.flush()?;
    for line in input.lines() {
        match parse_input(&line?) {
            Ok(Input::Request(command)) => match service.request(command) {
                Ok(reply) => match reply.blocking_recv() {
                    Ok(reply) => {
                        writeln!(output, "{reply:?}")?;
                        if command == Command::Shutdown {
                            return Ok(());
                        }
                    }
                    Err(error) => {
                        return Err(io::Error::other(error));
                    }
                },
                Err(error) => writeln!(output, "Service error: {error:?}")?,
            },
            Ok(Input::Status) => {
                let snapshot = service.snapshot();
                writeln!(
                    output,
                    "{snapshot:?}; cancelled jobs: {}",
                    snapshot.cancelled_count()
                )?;
            }
            Ok(Input::Help) => writeln!(output, "{COMMANDS}")?,
            Err(error) => writeln!(
                output,
                "Invalid command: {error:?}. Enter help for commands."
            )?,
        }
        output.flush()?;
    }
    Ok(())
}

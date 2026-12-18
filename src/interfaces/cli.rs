//! Command-line interface for Flatcode.

use std::io::{self, Write};
use std::process::ExitCode;

const USAGE: &str = "\
USAGE:
    flatcode [OPTION]

OPTIONS:
    -h, --help       Print this help
    -V, --version    Print the version
";

/// Runs the command-line interface with the arguments after the program name.
///
/// Returns exit code 2 for invalid usage and 1 if writing the response fails.
pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    write_response(args.into_iter(), io::stdout(), io::stderr()).unwrap_or(ExitCode::FAILURE)
}

fn write_response(
    mut args: impl Iterator<Item = String>,
    mut stdout: impl Write,
    mut stderr: impl Write,
) -> io::Result<ExitCode> {
    match (args.next().as_deref(), args.next()) {
        (Some("-h" | "--help"), None) => {
            write!(
                stdout,
                "flatcode - architecture-first software synthesis\n\n{USAGE}"
            )?;
            Ok(ExitCode::SUCCESS)
        }
        (Some("-V" | "--version"), None) => {
            writeln!(stdout, "flatcode {}", crate::version())?;
            Ok(ExitCode::SUCCESS)
        }
        (Some(argument), _) => {
            write!(
                stderr,
                "flatcode: unrecognised argument `{argument}`\n\n{USAGE}"
            )?;
            Ok(ExitCode::from(2))
        }
        (None, _) => {
            write!(stderr, "flatcode: no command given\n\n{USAGE}")?;
            Ok(ExitCode::from(2))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_output_reports_write_failure() {
        let args = [String::from("--version")].into_iter();
        let full_buffer: &mut [u8] = &mut [];
        let error = write_response(args, full_buffer, io::sink()).expect_err("no output capacity");

        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    }
}

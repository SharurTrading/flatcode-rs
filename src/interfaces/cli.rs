//! Command-line interface for Flatcode.

use std::process::ExitCode;

const USAGE: &str = "\
USAGE:
    flatcode [OPTION]

OPTIONS:
    -h, --help       Print this help
    -V, --version    Print the version
";

/// Runs the command-line interface with the arguments after the program name.
pub fn run<I>(args: I) -> ExitCode
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let first = args.next();
    let extra = args.next();

    match (first.as_deref(), extra) {
        (Some("-h" | "--help"), None) => {
            print!("flatcode - architecture-first software synthesis\n\n{USAGE}");
            ExitCode::SUCCESS
        }
        (Some("-V" | "--version"), None) => {
            println!("flatcode {}", crate::version());
            ExitCode::SUCCESS
        }
        (Some(argument), _) => {
            eprintln!("flatcode: unrecognised argument `{argument}`\n");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
        (None, _) => {
            eprint!("flatcode: no command given\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

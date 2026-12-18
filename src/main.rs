use std::process::ExitCode;

const USAGE: &str = "\
USAGE:
    flatcode [OPTION]

OPTIONS:
    -h, --help       Print this help
    -V, --version    Print the version
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    let extra = args.next();

    match (first.as_deref(), extra) {
        (Some("-h" | "--help"), None) => {
            print!("flatcode - architecture-first software synthesis\n\n{USAGE}");
            ExitCode::SUCCESS
        }
        (Some("-V" | "--version"), None) => {
            println!("flatcode {}", flatcode::version());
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

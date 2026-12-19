//! Command-line access to the pinned development fixture.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::application::{Bindings, PageTools, Pages, PilotError};

const USAGE: &str = "USAGE:
    flatcode get 'fast search' --out src/search.rs
    Omit --out to print Rust. Helpers and tests are included.
    --help all    Full reference and catalog map
    --version
";

const FULL_USAGE: &str = "\
USAGE:
    flatcode [OPTION]
    flatcode impact [--since SNAPSHOT] [--run | --reuse] [--json] [MODULE...]
    flatcode impact --snapshot
    flatcode stage --check PROJECT < delivery.json
    flatcode stage NEW_DIRECTORY [FILTERS] QUERY [--and [FILTERS] QUERY]...
    flatcode get [--reuse] [FILTERS] QUERY|- [--out FILE.rs]
    flatcode get --verus MODULE [--out FILE.verus]
    flatcode add [FILTERS] QUERY [--and [FILTERS] QUERY]...
    flatcode --find [FILTERS] QUERY [--find [FILTERS] QUERY]...
    flatcode --find [FILTERS] - < brief.md
    flatcode guide [--find [FILTERS] QUERY]...
    flatcode explore [FILTERS] [--json] [FOLDER]
    flatcode select [FILTERS] [--json] MODULE [TASK]
    flatcode find [FILTERS] QUERY
    flatcode catalog [--modules] [FILTERS] [--json] [--limit N] [--offset N]
    flatcode search [--modules] [FILTERS] [--details | --json] [--slot TARGET] [--limit N] [--offset N] QUERY
    flatcode search [FILTERS] [--json] --uses MODULE [MODULE...]
    flatcode brief PACKAGE
    flatcode handoff DIRECTORY MODULE [MODULE...]
    flatcode registry candidate MODULE OUT --revision COMMIT
    flatcode registry candidate PACKAGE OUT [FUNCTION DIVIDEND DIVISOR QUOTIENT]
    flatcode registry rerun PACKAGE IN OUT [FUNCTION DIVIDEND DIVISOR QUOTIENT]
    flatcode registry reuse PACKAGE RELEASE [FUNCTION DIVIDEND DIVISOR QUOTIENT]
    flatcode assemble MODULE [NEW_DIRECTORY] [--with MODULE]...
    flatcode assemble PACKAGE NEW_DIRECTORY [OPTIONS]
    flatcode fix SOURCE [--with MODULE]...  (print a proposed revision to stdout)
    flatcode replay DIRECTORY
    flatcode inspect PACKAGE
    flatcode preview PACKAGE [FUNCTION DIVIDEND DIVISOR QUOTIENT]
    flatcode prove MODULE [ASSEMBLED_DIRECTORY]
    flatcode verify PACKAGE [FUNCTION DIVIDEND DIVISOR QUOTIENT]

FILTERS:
    --folder PATH  --architectures  --completion sync|async
    --boundary inclusive|exclusive  --overflow reject|saturate|return_none
    --type NAME   exact name in the advertised interface
    --proof   require an available formal check for the module itself

PACKAGE:
    numeric.floor_div@1.0.0     optional FUNCTION DIVIDEND DIVISOR QUOTIENT
    Search by concept, folder, function or type. --uses finds compositions requiring every named module.
    Job examples only: brief PACKAGE lists optional --set NAME=VALUE settings.
    Versions may be omitted for local fixtures.
    Get prints a checked, self-contained module or writes a new file.
    Use - for a piped brief. --reuse accepts matching local export checks. --verus extracts a .verus specification instead.
    Preview prints Rust and tests. Assemble adds dependencies and prints caller imports.
    Modules default to a new parts/ directory. Use --with MODULE to add another module.
    Supply application data in your own code.
    Verify a library module or numeric.floor_div. Registry commands accept modules or numeric.floor_div.

OPTIONS:
    -h, --help       Print this help
    -V, --version    Print the version
";

/// Runs the command-line interface with the arguments after the program name.
///
/// Returns exit code 2 for invalid usage and 1 for package, verification or I/O failures.
pub fn run(
    args: impl IntoIterator<Item = String>,
    tools: &dyn PageTools,
    projects: &(
         impl crate::application::transactions::ProjectTools + crate::application::receipts::CatalogTools
     ),
    receipts: &impl crate::application::receipts::ReceiptTools,
    trust: &(
         impl crate::application::receipts::ReceiptTrust + crate::application::receipts::CatalogTrust
     ),
) -> ExitCode {
    let mut args: Vec<_> = args.into_iter().collect();
    match super::inputs::normalize(&mut args) {
        Ok(Some(notice)) => {
            let _ = writeln!(io::stderr().lock(), "flatcode: {notice}");
        }
        Ok(None) => {}
        Err(hint) => {
            let _ = writeln!(io::stderr().lock(), "flatcode: {hint}");
            return ExitCode::from(2);
        }
    }
    if let [action, flag] = args.as_slice()
        && action == "get"
        && matches!(flag.as_str(), "--help" | "-h")
    {
        args.remove(0);
    }
    if let [action, rest @ ..] = args.as_slice()
        && action == "impact"
    {
        return super::projects::print_result(super::impact::dispatch(rest, projects));
    }
    if args.first().is_some_and(|flag| flag == "--find") {
        return super::projects::print_result(super::discovery::guide(&args));
    }
    if let [action, rest @ ..] = args.as_slice()
        && action == "registry"
    {
        return super::projects::print_result(super::registry::dispatch(
            rest, projects, receipts, trust,
        ));
    }
    if let Some((action, rest)) = args.split_first()
        && matches!(
            action.as_str(),
            "get"
                | "stage"
                | "add"
                | "guide"
                | "prove"
                | "explore"
                | "select"
                | "find"
                | "catalog"
                | "search"
                | "brief"
                | "handoff"
                | "assemble"
                | "replay"
                | "fix"
        )
    {
        return super::projects::dispatch(action, rest, projects);
    }
    if let [action, pin] = args.as_slice()
        && action == "inspect"
        && let Some(item) = crate::application::catalog::Item::select(pin)
    {
        return super::projects::print_result(super::discovery::search(
            "search",
            &["--details".into(), item.pin.into()],
        ));
    }
    if let [action, pin] = args.as_slice()
        && matches!(action.as_str(), "preview" | "inspect" | "verify")
        && let Ok(build) = crate::application::transactions::Build::select(pin, &[])
    {
        use crate::application::transactions::{self, Build};
        let result = match (action.as_str(), build) {
            ("inspect", Build::Application(_)) => {
                super::discovery::search("search", &["--details".into(), pin.clone()])
            }
            ("preview", Build::Library(library)) => projects
                .preview_component(&library)
                .map_err(|e| e.to_string()),
            ("verify", Build::Library(library)) => {
                transactions::verify_module(projects, library).map_err(|e| e.to_string())
            }
            _ => {
                return write_response(&args, tools, io::stdout(), io::stderr())
                    .unwrap_or(ExitCode::FAILURE);
            }
        };
        return super::projects::print_result(result);
    }
    write_response(&args, tools, io::stdout(), io::stderr()).unwrap_or(ExitCode::FAILURE)
}

fn write_response(
    args: &[String],
    tools: &dyn PageTools,
    mut stdout: impl Write,
    mut stderr: impl Write,
) -> io::Result<ExitCode> {
    let Some((action, rest)) = args.split_first() else {
        write!(stderr, "flatcode: no command given\n\n{USAGE}")?;
        return Ok(ExitCode::from(2));
    };
    match (action.as_str(), rest) {
        ("-h" | "--help", []) => write!(stdout, "{USAGE}")?,
        ("-h" | "--help", [scope]) if scope == "all" => {
            writeln!(
                stdout,
                "{FULL_USAGE}\n{}\n{}",
                super::navigation::EXTENDED_GUIDE,
                super::navigation::map(false)
            )?;
        }
        ("-V" | "--version", []) => writeln!(stdout, "flatcode {}", crate::version())?,
        ("inspect", [pin]) => match Pages::inspect(pin, tools) {
            Ok(package) => write_contract(&package, &mut stdout)?,
            Err(error) => return report(&error, stderr),
        },
        (operation @ ("preview" | "verify"), [pin, names @ ..]) if matches!(names.len(), 0 | 4) => {
            let bindings = match names {
                [function, dividend, divisor, quotient] => Bindings {
                    function: function.clone(),
                    dividend: dividend.clone(),
                    divisor: divisor.clone(),
                    quotient: quotient.clone(),
                },
                _ => Bindings::job_list(),
            };
            let result = Pages::inspect(pin, tools).and_then(|package| {
                if operation == "verify" {
                    package.verify(&bindings)
                } else {
                    package.preview(&bindings)
                }
            });
            match result {
                Ok(output) => write!(stdout, "{output}")?,
                Err(error) => return report(&error, stderr),
            }
        }
        _ => {
            write!(
                stderr,
                "flatcode: unrecognised argument or invalid usage {action:?}\n\n{USAGE}"
            )?;
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn report(error: &PilotError, mut stderr: impl Write) -> io::Result<ExitCode> {
    writeln!(stderr, "flatcode: {error}")?;
    Ok(ExitCode::FAILURE)
}

fn write_contract(package: &Pages<'_>, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "{} (local fixture, no certification)", Pages::PIN)?;
    for guarantee in package.contract().guarantees() {
        writeln!(
            out,
            "{}  {}  assuming {}",
            guarantee.id(),
            guarantee.statement(),
            guarantee.assumptions().join(", ")
        )?;
    }
    for check in package.contract().checks() {
        writeln!(
            out,
            "required  {}  for {}",
            check.id(),
            check.guarantees().join(", ")
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoTools;

    impl PageTools for NoTools {
        fn check_pin(&self) -> Result<(), PilotError> {
            Err(PilotError::ChangedInputs)
        }

        fn render(&self, _: &Bindings) -> Result<String, PilotError> {
            panic!("version output must not render")
        }

        fn verify(&self, _: &str, _: &Bindings) -> Result<String, PilotError> {
            panic!("version output must not verify")
        }
    }

    #[test]
    fn version_output_reports_write_failure() {
        let args = [String::from("--version")];
        let full_buffer: &mut [u8] = &mut [];
        let error = write_response(&args, &NoTools, full_buffer, io::sink())
            .expect_err("no output capacity");

        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    }
}

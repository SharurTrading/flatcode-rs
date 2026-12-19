//! Independent acceptance of the job list page binding through the CLI.

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

const CALLER: &str = r#"
use std::num::NonZeroU64;

fn main() {
    let count_full_pages: fn(u64, NonZeroU64) -> u64 = pages::full_pages_for_items;
    let cases = [
        (0, 1, Some(0)),
        (0, 6, Some(0)),
        (1, 6, Some(0)),
        (5, 6, Some(0)),
        (6, 6, Some(1)),
        (12, 6, Some(2)),
        (13, 6, Some(2)),
        (1, 1, Some(1)),
        (0, 0, None),
        (13, 0, None),
        (u64::MAX, 0, None),
        (u64::MAX, 1, Some(u64::MAX)),
        (u64::MAX, 2, Some(9_223_372_036_854_775_807)),
        (u64::MAX, 6, Some(3_074_457_345_618_258_602)),
        (u64::MAX, u64::MAX, Some(1)),
        (18_446_744_073_709_551_614, u64::MAX, Some(0)),
    ];
    for (item_count, page_size, expected) in cases {
        let full_pages = NonZeroU64::new(page_size)
            .map(|size| count_full_pages(item_count, size));
        assert_eq!(full_pages, expected, "{item_count} items at {page_size} per page");
    }
}
"#;

fn flatcode(action: &str, pin: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flatcode-dev"))
        .args([action, pin])
        .output()
        .expect("run flatcode")
}

#[test]
fn inspect_exposes_the_pinned_contract_and_required_checks() {
    for pin in ["numeric.floor_div", "numeric.floor_div@1.0.0"] {
        let inspection = flatcode("inspect", pin);
        assert!(inspection.status.success(), "{inspection:?}");
        assert!(inspection.stderr.is_empty(), "{inspection:?}");
        let declaration = String::from_utf8(inspection.stdout).expect("UTF-8 inspection");
        let mut words =
            declaration.split(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '_');
        assert!(words.clone().any(|word| word == "numeric.floor_div"));
        assert!(words.any(|word| word == "1.0.0"));

        let declaration = declaration.to_lowercase();
        assert!(declaration.contains("divisor"));
        assert!(
            declaration.contains("positive")
                || declaration.contains("nonzero")
                || declaration.contains("non-zero")
                || declaration.contains("> 0")
                || declaration.contains(">0"),
            "positive divisor assumption missing: {declaration}"
        );
        assert!(declaration.contains("lower"), "{declaration}");
        assert!(declaration.contains("upper"), "{declaration}");
        assert!(declaration.contains("proof"), "{declaration}");
        assert!(declaration.contains("propert"), "{declaration}");
    }
}

#[test]
fn inspect_and_preview_reject_unknown_snippets_and_pins() {
    for action in ["inspect", "preview"] {
        for pin in ["numeric.ceil_div", "numeric.floor_div@2.0.0"] {
            let output = flatcode(action, pin);
            assert!(!output.status.success(), "{action} accepted {pin}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(!output.stderr.is_empty(), "{output:?}");
        }
    }
}

#[test]
fn preview_supplies_standalone_rust_that_counts_complete_pages() {
    let preview = flatcode("preview", "numeric.floor_div");
    let pinned_preview = flatcode("preview", "numeric.floor_div@1.0.0");
    assert!(preview.status.success(), "{preview:?}");
    assert!(pinned_preview.status.success(), "{pinned_preview:?}");
    assert!(preview.stderr.is_empty(), "{preview:?}");
    assert!(pinned_preview.stderr.is_empty(), "{pinned_preview:?}");
    assert_eq!(preview.stdout, pinned_preview.stdout);

    let source = String::from_utf8(preview.stdout).expect("UTF-8 Rust source");
    assert!(source.contains("item_count"));
    assert!(source.contains("page_size"));
    assert!(source.contains("///") || source.contains("#[doc"));

    let directory = tempfile::tempdir().expect("create isolated acceptance directory");
    let result = compile_and_exercise_preview(&source, directory.path());
    directory.close().expect("remove acceptance directory");
    result.expect("independently compile and exercise emitted Rust");
}

fn compile_and_exercise_preview(source: &str, directory: &Path) -> io::Result<()> {
    fs::write(directory.join("pages.rs"), source)?;
    fs::write(directory.join("caller.rs"), CALLER)?;

    run_checked(
        rustc_in(directory).args([
            "--crate-name",
            "pages",
            "--crate-type=rlib",
            "pages.rs",
            "-o",
            "libpages.rlib",
        ]),
        "compile preview",
    )?;

    let executable = format!("caller{}", env::consts::EXE_SUFFIX);
    run_checked(
        rustc_in(directory)
            .args(["caller.rs", "--extern", "pages=libpages.rlib", "-o"])
            .arg(&executable),
        "compile independent caller",
    )?;
    run_checked(
        Command::new(directory.join(executable)).current_dir(directory),
        "exercise independent caller",
    )
}

fn rustc_in(directory: &Path) -> Command {
    let compiler = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut command = Command::new(compiler);
    command.current_dir(directory).args([
        "--edition=2024",
        "-Dunsafe_code",
        "-Coverflow-checks=yes",
    ]);
    command
}

fn run_checked(command: &mut Command, stage: &str) -> io::Result<()> {
    let output = command.output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{stage}: {output:?}")))
    }
}

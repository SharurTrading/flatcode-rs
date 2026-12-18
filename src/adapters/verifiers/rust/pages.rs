use crate::adapters::languages::rust::{RenderError, render_pages};
use crate::application::Bindings;
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::Duration;

/// A required check could not establish evidence.
#[derive(Debug)]
pub enum VerifyError {
    /// The requested binding is invalid.
    Binding(RenderError),
    /// The source differs from the protected rendering for that binding.
    SourceMismatch,
    /// An I/O or process execution operation failed.
    Execution {
        /// The operation that failed.
        check: &'static str,
        /// Underlying execution error.
        error: io::Error,
    },
    /// A required check failed.
    Failed {
        /// Name of the failed check.
        check: &'static str,
        /// Diagnostic from the check.
        detail: String,
    },
    /// The required proof tool is absent or cannot decide the query.
    Unsupported(String),
    /// The proof tool exceeded the protected time limit.
    TimedOut,
}

impl fmt::Display for VerifyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binding(error) => error.fmt(formatter),
            Self::SourceMismatch => {
                formatter.write_str("source differs from the protected rendering")
            }
            Self::Execution { check, error } => write!(formatter, "Errored: {check}: {error}"),
            Self::Failed { check, detail } => write!(formatter, "Failed: {check}: {detail}"),
            Self::Unsupported(detail) => write!(formatter, "Unsupported: quotient.proof: {detail}"),
            Self::TimedOut => formatter.write_str("Timeout: quotient.proof"),
        }
    }
}

impl Error for VerifyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Binding(error) => Some(error),
            Self::Execution { error, .. } => Some(error),
            _ => None,
        }
    }
}

const PROOF_QUERY: &str = r"
(set-option :timeout 5000)
(set-logic QF_NIA)
(declare-const dividend Int)
(declare-const divisor Int)
(assert (and (<= 0 dividend)
             (<= dividend 18446744073709551615)
             (< 0 divisor)
             (<= divisor 18446744073709551615)))
(define-fun quotient () Int (div dividend divisor))
(assert (or (> (* quotient divisor) dividend)
            (>= dividend (* (+ quotient 1) divisor))))
(get-info :version)
(check-sat)
";

fn execution_error(check: &'static str, error: io::Error) -> VerifyError {
    VerifyError::Execution { check, error }
}

fn diagnostics(output: &Output) -> String {
    format!(
        "{}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout).trim(),
        String::from_utf8_lossy(&output.stderr).trim()
    )
}

fn run_checked(command: &mut Command, check: &'static str) -> Result<Output, VerifyError> {
    let output = command
        .output()
        .map_err(|error| execution_error(check, error))?;
    if !output.status.success() {
        return Err(VerifyError::Failed {
            check,
            detail: diagnostics(&output),
        });
    }
    Ok(output)
}

fn rustc(directory: &Path) -> Command {
    let mut command = Command::new("rustc");
    command.current_dir(directory).args([
        "--edition=2024",
        "--crate-name",
        "floor_div_preview",
        "-Dwarnings",
        "-Dunsafe_code",
        "-Dmissing_docs",
        "-Coverflow-checks=yes",
    ]);
    command
}

fn require_cases(check: &'static str, output: &[u8], count: usize) -> Result<(), VerifyError> {
    let summary = format!(
        "test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
    );
    if !String::from_utf8_lossy(output)
        .lines()
        .any(|line| line.starts_with(&summary))
    {
        return Err(VerifyError::Failed {
            check,
            detail: format!(
                "expected {count} executed cases, received {}",
                String::from_utf8_lossy(output)
            ),
        });
    }
    Ok(())
}

fn check_rust(source: &str) -> Result<String, VerifyError> {
    let directory = tempfile::tempdir().map_err(|error| execution_error("isolation", error))?;
    let path = directory.path();
    fs::write(path.join("pages.rs"), source)
        .map_err(|error| execution_error("isolation", error))?;
    // Rustup resolves directory overrides from the subprocess working directory.
    fs::write(
        path.join("rust-toolchain.toml"),
        include_bytes!("../../../../rust-toolchain.toml"),
    )
    .map_err(|error| execution_error("toolchain selection", error))?;
    let version = run_checked(
        Command::new("rustc").current_dir(path).arg("--version"),
        "Rust toolchain",
    )?;
    run_checked(
        rustc(path).args([
            "--crate-type=rlib",
            "pages.rs",
            "-o",
            "libfloor_div_preview.rlib",
        ]),
        "Rust compilation",
    )?;
    let executable = format!("pages_test{}", std::env::consts::EXE_SUFFIX);
    run_checked(
        rustc(path)
            .args(["--test", "pages.rs", "-o"])
            .arg(&executable),
        "Rust test compilation",
    )?;
    let tests = run_checked(
        Command::new(path.join(executable))
            .current_dir(path)
            .arg("--format=pretty"),
        "quotient.property",
    )?;
    require_cases("quotient.property", &tests.stdout, 2)?;
    let docs = run_checked(
        Command::new("rustdoc").current_dir(path).args([
            "--test",
            "--edition=2024",
            "--crate-name",
            "floor_div_preview",
            "--extern",
            "floor_div_preview=libfloor_div_preview.rlib",
            "-Dwarnings",
            "pages.rs",
        ]),
        "quotient.example",
    )?;
    require_cases("quotient.example", &docs.stdout, 1)?;
    directory
        .close()
        .map_err(|error| execution_error("isolation cleanup", error))?;
    Ok(String::from_utf8_lossy(&version.stdout).trim().to_owned())
}

fn wait_for_prover(child: &mut Child) -> Result<(), VerifyError> {
    // Z3 also enforces its internal timeout. Polling bounds how long we wait for its exit.
    for _ in 0..100 {
        if child
            .try_wait()
            .map_err(|error| execution_error("quotient.proof", error))?
            .is_some()
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(VerifyError::TimedOut)
}

fn send_query(child: &mut Child) -> Result<(), VerifyError> {
    let mut stdin = child.stdin.take().ok_or_else(|| {
        execution_error(
            "quotient.proof",
            io::Error::other("prover stdin unavailable"),
        )
    })?;
    stdin
        .write_all(PROOF_QUERY.as_bytes())
        .map_err(|error| execution_error("quotient.proof", error))?;
    drop(stdin);
    wait_for_prover(child)
}

fn terminate_prover(child: &mut Child) -> Result<(), VerifyError> {
    if child
        .try_wait()
        .map_err(|error| execution_error("quotient.proof cleanup", error))?
        .is_none()
    {
        child
            .kill()
            .map_err(|error| execution_error("quotient.proof cleanup", error))?;
    }
    child
        .wait()
        .map_err(|error| execution_error("quotient.proof cleanup", error))?;
    Ok(())
}

fn check_proof_output(output: &Output) -> Result<String, VerifyError> {
    let result = String::from_utf8_lossy(&output.stdout);
    let mut lines = result.lines();
    let version = lines.next().and_then(|line| {
        line.strip_prefix("(:version \"")
            .and_then(|line| line.strip_suffix("\")"))
            .filter(|version| !version.trim().is_empty())
    });
    let verdict = lines.next();
    if verdict == Some("timeout") {
        return Err(VerifyError::TimedOut);
    }
    if verdict == Some("unknown") {
        return Err(VerifyError::Unsupported(diagnostics(output)));
    }
    if output.status.success()
        && verdict == Some("unsat")
        && output.stderr.is_empty()
        && lines.next().is_none()
        && let Some(version) = version
    {
        return Ok(version.to_owned());
    }
    Err(VerifyError::Failed {
        check: "quotient.proof",
        detail: diagnostics(output),
    })
}

fn prove_bounds(directory: &Path) -> Result<String, VerifyError> {
    let mut child = Command::new("z3")
        .current_dir(directory)
        .args(["-in", "-T:5"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                VerifyError::Unsupported(error.to_string())
            } else {
                execution_error("quotient.proof", error)
            }
        })?;
    if let Err(error) = send_query(&mut child) {
        terminate_prover(&mut child)?;
        return Err(error);
    }
    let output = child
        .wait_with_output()
        .map_err(|error| execution_error("quotient.proof", error))?;
    check_proof_output(&output)
}

/// Execute the protected proof and Rust checks for a bound floor division preview.
///
/// # Errors
///
/// Returns an error for changed source, invalid names, unavailable tools, timeouts or
/// any failed required check.
pub fn verify_pages(source: &str, bindings: &Bindings) -> Result<String, VerifyError> {
    if render_pages(bindings).map_err(VerifyError::Binding)? != source {
        return Err(VerifyError::SourceMismatch);
    }
    let version = check_rust(source)?;
    let directory = tempfile::tempdir().map_err(|error| execution_error("isolation", error))?;
    let prover = prove_bounds(directory.path())?;
    directory
        .close()
        .map_err(|error| execution_error("isolation cleanup", error))?;
    Ok(format!(
        "Passed: Rust compilation ({version}, edition 2024, overflow checks enabled).\n\
         Passed: quotient.property, both quotient bounds over 90 positive-divisor input pairs drawn from [0, 1, 2, 5, 6, 7, 12, 13, u64::MAX - 1, u64::MAX], using checked u128 arithmetic, caller zero rejection and boundary cases.\n\
         Passed: quotient.example, executable rustdoc for 13 divided by 6 and zero rejection.\n\
         Proven: quotient.proof, Z3 {prover} returned UNSAT (5-second solver limit) for a counterexample to either quotient bound over mathematical integer division on unsigned 64-bit inputs and a positive divisor.\n\
         Scope: isolated source and mathematical model. Rust execution evidence is sampled.\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_must_supply_a_version_and_an_unambiguous_verdict() {
        let mut output = Output {
            status: std::process::ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        };
        for verdict in ["sat", "unknown", "timeout", "", "unsat\nsat"] {
            output.stdout = format!("(:version \"5.5.0\")\n{verdict}\n").into_bytes();
            assert!(check_proof_output(&output).is_err());
        }
        output.stdout = b"unsat\n".to_vec();
        assert!(check_proof_output(&output).is_err());
        output.stdout = b"(:version \"5.5.0\")\nunsat\n".to_vec();
        assert!(check_proof_output(&output).is_ok());
        output.stderr = b"diagnostic".to_vec();
        assert!(check_proof_output(&output).is_err());
    }

    #[test]
    fn empty_or_filtered_runs_cannot_establish_a_guarantee() {
        for output in [
            "",
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out;",
            "test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out;",
        ] {
            assert!(require_cases("quotient.property", output.as_bytes(), 2).is_err());
        }
    }

    #[test]
    fn rejects_altered_implementation() -> Result<(), VerifyError> {
        let bindings = Bindings::job_list();
        let preview = render_pages(&bindings).map_err(VerifyError::Binding)?;
        let changed = preview.replace("item_count / page_size", "0");
        assert!(matches!(
            verify_pages(&changed, &bindings),
            Err(VerifyError::SourceMismatch)
        ));
        Ok(())
    }

    #[test]
    fn rejects_source_from_other_bindings() -> Result<(), VerifyError> {
        let mut bindings = Bindings::job_list();
        let preview = render_pages(&bindings).map_err(VerifyError::Binding)?;
        bindings.function = "complete_groups".into();
        assert!(matches!(
            verify_pages(&preview, &bindings),
            Err(VerifyError::SourceMismatch)
        ));
        Ok(())
    }
}

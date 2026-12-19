use super::{library, snapshot::invalid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Seek},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

pub(super) const VERSION: &str = "0.2026.12.13.c2ee748";
pub(super) const COMMIT: &str = "c2ee7483d80a0141c54b29955b53c1b4f8774bf6";
const FLAGS: [&str; 5] = [
    "--no-cheating",
    "--output-json",
    "--rlimit",
    "10",
    "--crate-type=lib",
];

pub(super) fn unit(implementation: &str, specification: &str) -> io::Result<String> {
    let (source, tests) = implementation
        .split_once("\n#[cfg(test)]\n")
        .ok_or_else(|| invalid("missing contract boundary"))?;
    let (docs, body) = source
        .split_once("\n\n")
        .ok_or_else(|| invalid("missing module docs"))?;
    let (before, function) = body
        .split_once("#[must_use]\npub fn ")
        .ok_or_else(|| invalid("missing proof target"))?;
    if !tests.starts_with("mod tests {")
        || specification.trim().is_empty()
        || function.contains("pub fn ")
    {
        return Err(invalid("expected one specified function"));
    }
    Ok(format!(
        "{docs}\n\nuse vstd::prelude::*;\n{before}#[verus_spec(result => ensures\n{specification})]\n#[must_use]\npub fn {function}"
    ))
}

fn verify(path: &Path, file: &str) -> io::Result<Value> {
    let mut output = tempfile::tempfile()?;
    let mut command = Command::new("verus");
    command
        .current_dir(path)
        .env_clear()
        .env("RUSTUP_TOOLCHAIN", "1.100.1");
    for key in ["PATH", "HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    let mut child = command
        .args(FLAGS)
        .arg(file)
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .spawn()
        .map_err(|error| invalid(format!("cannot run Verus {VERSION} from PATH: {error}")))?;
    for _ in 0..3000 {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(invalid(format!("Verus verification failed ({status})")));
            }
            output.rewind()?;
            return Ok(serde_json::from_reader(output.take(4 * 1024 * 1024))?);
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    child.wait()?;
    Err(io::Error::new(io::ErrorKind::TimedOut, "Verus timed out"))
}

fn validate(report: &Value, target: &str) -> io::Result<()> {
    validate_outcome(&report["verus"], &report["verification-results"])?;
    if report["func-details"][target]["failed_proof_notes"] != json!([]) {
        return Err(invalid("missing or incomplete Verus target"));
    }
    Ok(())
}

fn validate_outcome(tool: &Value, results: &Value) -> io::Result<()> {
    if tool["version"] != VERSION
        || tool["commit"] != COMMIT
        || tool["profile"] != "release"
        || !tool["toolchain"]
            .as_str()
            .is_some_and(|name| name.starts_with("1.100.1-"))
        || tool["platform"]["os"] != std::env::consts::OS
        || tool["platform"]["arch"] != std::env::consts::ARCH
    {
        return Err(invalid(format!(
            "expected the native release of Verus {VERSION} with Rust 1.100.1"
        )));
    }
    if results["success"] != true
        || results["verified"] != 1
        || results["errors"] != 0
        || results["encountered-error"] != false
        || results["encountered-vir-error"] != false
        || results["is-verifying-entire-crate"] != true
    {
        return Err(invalid("incomplete Verus verification"));
    }
    Ok(())
}

fn hash(bytes: &str) -> String {
    Sha256::digest(bytes)
        .map(|byte| format!("{byte:02x}"))
        .join("")
}

struct Obligation<'a> {
    pin: &'a str,
    target: String,
    implementation: &'static str,
    specification: &'static str,
    verification: String,
}

impl<'a> Obligation<'a> {
    fn load(pin: &'a str) -> io::Result<Self> {
        let name = library::module(pin)?;
        let implementation = library::source(pin)?;
        let specification = library::specification(pin)?
            .ok_or_else(|| invalid(format!("no formal specification for {pin}")))?;
        let verification = unit(implementation, specification)?;
        let function = implementation
            .split_once("pub fn ")
            .and_then(|(_, body)| body.split_once('('))
            .map(|(function, _)| function)
            .ok_or_else(|| invalid("missing function"))?;
        Ok(Self {
            pin,
            target: format!("{name}::{function}"),
            implementation,
            specification,
            verification,
        })
    }

    fn report(&self, tool: &Value, results: &Value) -> Value {
        json!({
            "module":self.pin, "function":self.target, "status":"proven",
            "scope":"Isolated function under Verus and vstd semantics on the reported target",
            "postconditions":self.specification, "source_sha256":hash(self.implementation),
            "unit_sha256":hash(&self.verification), "flags":FLAGS, "verus":tool, "results":results
        })
    }
}

pub(super) fn prove(pin: &str, directory: Option<&Path>) -> io::Result<String> {
    let obligation = Obligation::load(pin)?;
    let name = library::module(pin)?;
    let file = format!("{name}.rs");
    if let Some(root) = directory
        && (fs::read(root.join("src").join(&file))? != obligation.implementation.as_bytes()
            || fs::read(root.join(".flatcode/proofs").join(format!("{name}.verus")))?
                != obligation.verification.as_bytes())
    {
        return Err(invalid("stale implementation or verification unit"));
    }
    let workspace = tempfile::tempdir()?;
    fs::write(workspace.path().join(&file), &obligation.verification)?;
    let report = verify(workspace.path(), &file)?;
    validate(&report, &obligation.target)?;
    Ok(obligation
        .report(&report["verus"], &report["verification-results"])
        .to_string())
}

pub(super) fn matches_report(pin: &str, report: &str) -> io::Result<bool> {
    let Ok(stored) = serde_json::from_str::<Value>(report) else {
        return Ok(false);
    };
    let tool = &stored["verus"];
    let results = &stored["results"];
    Ok(validate_outcome(tool, results).is_ok()
        && stored == Obligation::load(pin)?.report(tool, results))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_range_report() -> Value {
        let target = "page_range::page_range";
        json!({
            "verus":{"version":VERSION, "commit":COMMIT, "profile":"release",
                "toolchain":"1.100.1-test", "platform":{"os":std::env::consts::OS,"arch":std::env::consts::ARCH}},
            "verification-results":{"success":true, "errors":0, "verified":1,
                "encountered-error":false, "encountered-vir-error":false, "is-verifying-entire-crate":true},
            "func-details":{(target):{"failed_proof_notes":[]}}
        })
    }

    #[test]
    fn cached_proof_must_match_the_exact_obligation_and_verified_scope() {
        let pin = "data.page_range@0.1.0";
        let raw = page_range_report();
        let report = Obligation::load(pin)
            .unwrap()
            .report(&raw["verus"], &raw["verification-results"]);
        assert!(matches_report(pin, &report.to_string()).unwrap());
        for path in [
            "/status",
            "/module",
            "/function",
            "/unit_sha256",
            "/source_sha256",
            "/postconditions",
            "/scope",
            "/flags",
            "/verus/commit",
            "/results/verified",
        ] {
            let mut changed = report.clone();
            *changed.pointer_mut(path).unwrap() = Value::Null;
            assert!(
                !matches_report(pin, &changed.to_string()).unwrap(),
                "{path}"
            );
        }
    }

    #[test]
    fn require_complete_native_verification_of_the_named_function() {
        let report = page_range_report();
        let target = "page_range::page_range";
        validate(&report, target).unwrap();
        assert!(validate(&report, "other::function").is_err());
        for (pointer, value) in [
            ("/verus/version", json!("unknown")),
            ("/verus/commit", Value::Null),
            ("/verification-results/verified", json!(0)),
            ("/verification-results/success", json!(false)),
            ("/verification-results/errors", json!(1)),
            (
                "/verification-results/is-verifying-entire-crate",
                json!(false),
            ),
            ("/verification-results/encountered-vir-error", json!(true)),
            ("/verification-results/encountered-error", Value::Null),
            (
                "/func-details/page_range::page_range/failed_proof_notes",
                json!(["failed"]),
            ),
        ] {
            let mut broken = report.clone();
            *broken.pointer_mut(pointer).unwrap() = value;
            assert!(validate(&broken, target).is_err(), "{pointer}");
        }
    }
}

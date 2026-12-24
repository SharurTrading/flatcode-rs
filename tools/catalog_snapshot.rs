//! A historical test run can inform selection, never authorize an export.
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

fn hash_sources(hash: &mut Sha256, path: &Path) -> io::Result<()> {
    if path.is_dir() {
        let mut files = fs::read_dir(path)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;
        files.sort();
        for file in files {
            if file != Path::new("validation/target")
                && file != Path::new("validation/snapshot.sha256")
            {
                hash_sources(hash, &file)?;
            }
        }
    } else {
        hash.update(path.to_string_lossy().replace('\\', "/").as_bytes());
        hash.update([0]);
        hash.update(Sha256::digest(fs::read(path)?));
    }
    Ok(())
}

pub(super) fn record_scope(out: &Path) -> io::Result<()> {
    let mut hash = Sha256::new();
    for input in [
        "catalog/rust",
        "catalog/components.rs",
        "tests/scenarios",
        "validation",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "check",
        "tools/check_proofs.py",
        "tools/check_catalog_snapshot.py",
        "src/adapters/projects/proofs.rs",
        "tools/index_catalog.rs",
        "tools/catalog_snapshot.rs",
    ] {
        if input != "validation" {
            writeln!(io::stdout(), "cargo::rerun-if-changed={input}")?;
        }
        hash_sources(&mut hash, Path::new(input))?;
    }
    // Watching the nested Cargo target would rebuild Flatcode after every property run.
    for entry in fs::read_dir("validation")? {
        let path = entry?.path();
        if path.is_file() {
            writeln!(io::stdout(), "cargo::rerun-if-changed={}", path.display())?;
        }
    }
    let mut digest = String::new();
    for byte in hash.finalize() {
        use std::fmt::Write as _;
        write!(digest, "{byte:02x}").map_err(io::Error::other)?;
    }
    fs::write(out.join("catalog.sha256"), &digest)?;
    let reviewed = fs::read_to_string("validation/snapshot.sha256")?;
    writeln!(
        io::stdout(),
        "cargo::rustc-env=CATALOG_SNAPSHOT={}",
        if reviewed.trim() == digest {
            "passed"
        } else {
            "stale"
        }
    )
}

// Reviewed participants in validation/symbolic.rs. Each harness checks one bounded property.
const SYMBOLIC: &[&str] = &[
    "job_slack",
    "time_window",
    "chebyshev_distance",
    "manhattan_distance",
    "split_epoch_seconds",
    "split_panel_widths",
    "center_content_span",
    "month_offset",
    "pcm_frame_count",
    "premultiply_rgba",
    "unpremultiply_rgba",
    "file_part_span",
    "grid_index",
    "round_ratio_half_even",
    "revision_mailbox",
    "revision_status",
];

pub(super) fn suite(folder: &str, file: &str) -> Option<&'static str> {
    if folder.starts_with("ui/egui/") {
        let prefix = format!("#[test]\nfn {}_", file.strip_suffix(".rs")?);
        return [
            include_str!("../tests/scenarios/ui_editors.rs"),
            include_str!("../tests/scenarios/ui_shells.rs"),
            include_str!("../tests/scenarios/ui_workflows.rs"),
        ]
        .iter()
        .any(|tests| tests.contains(&prefix))
        .then_some("headless interaction");
    }
    let path = format!("#[path = \"../catalog/rust/{folder}/{file}\"]");
    if !include_str!("../validation/lib.rs").contains(&path) {
        return None;
    }
    if SYMBOLIC.contains(&file.strip_suffix(".rs")?) {
        Some("property suite + bounded Kani scenario")
    } else {
        Some("property suite participant")
    }
}

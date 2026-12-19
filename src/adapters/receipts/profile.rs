use std::{
    collections::BTreeMap,
    env, fs,
    io::{BufReader, Read},
    path::{Path, PathBuf},
    process::Command,
};

use sha2::{Digest, Sha256};

use crate::application::receipts::ReceiptError;

use super::seal::{digest, error, hex};

const TOOLCHAIN: &[u8] = include_bytes!("../../../rust-toolchain.toml");

// Loader injection can change a protected check without changing its executable.
const INJECTION_VARIABLES: &[&str] = &[
    "LD_PRELOAD",
    "LD_AUDIT",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "DYLD_FALLBACK_LIBRARY_PATH",
    "DYLD_FALLBACK_FRAMEWORK_PATH",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTDOCFLAGS",
    "RUSTFLAGS",
];

pub(in crate::adapters) fn fingerprint(path: &Path) -> Result<String, ReceiptError> {
    let mut file = BufReader::new(fs::File::open(path).map_err(error)?);
    let mut digest = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let count = file.read(&mut buffer).map_err(error)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(hex(&digest.finalize()))
}

pub(in crate::adapters) fn tree_fingerprint(path: &Path) -> Result<String, ReceiptError> {
    let mut entries = fs::read_dir(path)
        .map_err(error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(error)?;
    entries.sort_unstable_by_key(std::fs::DirEntry::file_name);
    let mut manifest = Sha256::new();
    for entry in entries {
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| error("non-UTF-8 toolchain member"))?;
        let kind = entry.file_type().map_err(error)?;
        let path = entry.path();
        let (kind, hash) = if kind.is_dir() {
            ("directory", tree_fingerprint(&path)?)
        } else if fs::metadata(&path).map_err(error)?.is_file() {
            ("file", fingerprint(&path)?)
        } else {
            return Err(error("unsupported toolchain member"));
        };
        manifest.update(digest(name.as_bytes()));
        manifest.update(digest(kind.as_bytes()));
        manifest.update(hash);
    }
    Ok(hex(&manifest.finalize()))
}

fn executable(name: &str, paths: &[PathBuf]) -> Result<PathBuf, ReceiptError> {
    let filename = format!("{name}{}", env::consts::EXE_SUFFIX);
    for directory in paths {
        let file = directory.join(&filename);
        if file.is_file() {
            return fs::canonicalize(file).map_err(error);
        }
    }
    Err(error(format!("required executable {name} is unavailable")))
}

fn output(directory: &Path, name: &str, arguments: &[&str]) -> Result<String, ReceiptError> {
    let result = Command::new(name)
        .current_dir(directory)
        .args(arguments)
        .output()
        .map_err(error)?;
    if !result.status.success() || !result.stderr.is_empty() {
        return Err(error(format!(
            "unable to identify {name}: {}",
            result.status
        )));
    }
    String::from_utf8(result.stdout)
        .map(|text| text.trim().to_owned())
        .map_err(error)
}

fn identify_tool(
    manifest: &mut BTreeMap<String, String>,
    directory: &Path,
    paths: &[PathBuf],
    name: &str,
    arguments: &[&str],
) -> Result<(), ReceiptError> {
    let executable = executable(name, paths)?;
    manifest.insert(
        format!("{name}.path"),
        executable.to_string_lossy().into_owned(),
    );
    manifest.insert(format!("{name}.sha256"), fingerprint(&executable)?);
    manifest.insert(
        format!("{name}.version"),
        output(directory, name, arguments)?,
    );
    Ok(())
}

pub(super) fn observe() -> Result<BTreeMap<String, String>, ReceiptError> {
    for variable in INJECTION_VARIABLES {
        if env::var_os(variable).is_some_and(|value| !value.is_empty()) {
            return Err(error(format!("unsupported execution override {variable}")));
        }
    }
    let path = env::var_os("PATH").ok_or_else(|| error("missing executable search path"))?;
    let paths = env::split_paths(&path).collect::<Vec<_>>();
    if paths.iter().any(|path| !path.is_absolute()) {
        return Err(error("relative executable search path is unsupported"));
    }
    let directory = tempfile::tempdir().map_err(error)?;
    let root = directory.path();
    fs::write(root.join("rust-toolchain.toml"), TOOLCHAIN).map_err(error)?;
    let mut manifest = BTreeMap::from([
        ("os".to_owned(), env::consts::OS.to_owned()),
        ("architecture".to_owned(), env::consts::ARCH.to_owned()),
        ("platform".to_owned(), output(root, "uname", &["-srm"])?),
        ("path".to_owned(), digest(path.as_encoded_bytes())),
        (
            "profile".to_owned(),
            "isolated Rust 2024, warnings and unsafe code denied, overflow checks enabled; no dependencies beyond the toolchain standard library; Z3 -in -T:5; unfiltered unit and doctest runs".to_owned(),
        ),
        ("engine.version".to_owned(), crate::version().to_owned()),
        ("engine.receipt-policy".to_owned(), digest(include_bytes!("../../application/receipts/workflow.rs"))),
        ("engine.receipt-schema".to_owned(), digest(include_bytes!("../../application/receipts/evidence.rs"))),
        ("engine.sealing".to_owned(), digest(include_bytes!("seal.rs"))),
        ("engine.materialization".to_owned(), digest(include_bytes!("local.rs"))),
        ("engine.profile".to_owned(), digest(include_bytes!("profile.rs"))),
        ("engine.dependencies".to_owned(), digest(include_bytes!("../../../Cargo.lock"))),
    ]);
    identify_tool(&mut manifest, root, &paths, "z3", &["--version"])?;
    identify_tool(&mut manifest, root, &paths, "rustc", &["-vV"])?;
    identify_tool(&mut manifest, root, &paths, "rustdoc", &["-vV"])?;
    if let Some(override_toolchain) = env::var_os("RUSTUP_TOOLCHAIN") {
        manifest.insert(
            "rustup.override".to_owned(),
            digest(override_toolchain.as_encoded_bytes()),
        );
    }
    let channel = std::str::from_utf8(TOOLCHAIN)
        .map_err(error)?
        .lines()
        .find_map(|line| {
            line.strip_prefix("channel = \"")
                .and_then(|line| line.strip_suffix('"'))
        })
        .ok_or_else(|| error("invalid pinned toolchain"))?;
    let release = format!("release: {channel}");
    if ["rustc.version", "rustdoc.version"].iter().any(|name| {
        !manifest
            .get(*name)
            .is_some_and(|version| version.lines().any(|line| line == release))
    }) {
        return Err(error(
            "selected Rust compiler differs from the pinned toolchain",
        ));
    }
    let sysroot = output(root, "rustc", &["--print", "sysroot"])?;
    let actual = Path::new(&sysroot);
    if !actual.is_absolute() {
        return Err(error("invalid toolchain root"));
    }
    for name in ["rustc", "rustdoc"] {
        let path = actual
            .join("bin")
            .join(format!("{name}{}", env::consts::EXE_SUFFIX));
        manifest.insert(format!("toolchain.{name}"), fingerprint(&path)?);
    }
    manifest.insert("toolchain.root".to_owned(), sysroot.clone());
    manifest.insert(
        "toolchain.libraries".to_owned(),
        tree_fingerprint(&actual.join("lib"))?,
    );
    directory.close().map_err(error)?;
    Ok(manifest)
}

use std::{
    collections::BTreeMap,
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::Value;

use crate::adapters::receipts::{fingerprint, tree_fingerprint};

use super::{
    proofs,
    snapshot::{digest, invalid, run},
    toolchain::Toolchain,
};

fn file_digest(path: &Path) -> io::Result<String> {
    if !path.is_file() {
        return Err(invalid(format!(
            "missing execution input {}",
            path.display()
        )));
    }
    fingerprint(path).map_err(io::Error::other)
}

fn manifest_digest(manifest: &BTreeMap<String, String>) -> io::Result<String> {
    digest(serde_json::to_vec(manifest)?.as_slice())
}

fn tree_digest(root: &Path) -> io::Result<String> {
    tree_fingerprint(root).map_err(io::Error::other)
}

fn executable(name: &str, path: &OsStr) -> io::Result<PathBuf> {
    let name = format!("{name}{}", env::consts::EXE_SUFFIX);
    for directory in env::split_paths(path) {
        let candidate = directory.join(&name);
        if let Ok(metadata) = candidate.metadata()
            && metadata.is_file()
        {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                use rustix::fs::{Access, AtFlags, CWD, accessat};
                if accessat(CWD, &candidate, Access::EXEC_OK, AtFlags::EACCESS).is_err() {
                    continue;
                }
            }
            return candidate.canonicalize();
        }
    }
    Err(invalid(format!("missing executable {name}")))
}

fn record_file(manifest: &mut BTreeMap<String, String>, name: &str, path: &Path) -> io::Result<()> {
    let real = path.canonicalize()?;
    manifest.insert(format!("{name}.path"), real.to_string_lossy().into_owned());
    manifest.insert(format!("{name}.sha256"), file_digest(&real)?);
    Ok(())
}

fn record_toolchain(
    manifest: &mut BTreeMap<String, String>,
    tools: &Toolchain<'_>,
    host: &str,
) -> io::Result<()> {
    let bin = tools.bin();
    let sysroot = bin
        .parent()
        .ok_or_else(|| invalid("missing Rust sysroot"))?;
    if !sysroot.is_absolute() {
        return Err(invalid("relative Rust sysroot"));
    }
    for name in ["rustc", "rustdoc", "cargo", "cargo-fmt", "rustfmt"] {
        executable(name, bin.as_os_str())?;
    }
    manifest.insert(
        "toolchain.root".into(),
        sysroot.to_string_lossy().into_owned(),
    );
    manifest.insert("toolchain.bin".into(), tree_digest(bin)?);
    let lib = sysroot.join("lib");
    for entry in fs::read_dir(&lib)? {
        let entry = entry?;
        if entry.file_name() == "rustlib" {
            continue;
        }
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| invalid("invalid Rust library path"))?;
        let path = entry.path();
        let hash = if entry.file_type()?.is_dir() {
            tree_digest(&path)?
        } else {
            file_digest(&path)?
        };
        manifest.insert(format!("toolchain.lib.{name}"), hash);
    }
    manifest.insert(
        "toolchain.host".into(),
        tree_digest(&lib.join("rustlib").join(host))?,
    );
    Ok(())
}

fn record_dependencies(
    manifest: &mut BTreeMap<String, String>,
    tools: &Toolchain<'_>,
    root: &Path,
    host: &str,
) -> io::Result<()> {
    tools.cargo(&["tree", "--offline", "--depth", "0"])?;
    let metadata: Value = serde_json::from_str(&tools.cargo(&[
        "metadata",
        "--frozen",
        "--format-version",
        "1",
        "--filter-platform",
        host,
    ])?)?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| invalid("missing resolved Cargo packages"))?;
    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or_else(|| invalid("missing Cargo resolution"))?;
    for node in nodes {
        let id = node["id"]
            .as_str()
            .ok_or_else(|| invalid("missing Cargo package ID"))?;
        let package = packages
            .iter()
            .find(|candidate| candidate["id"] == id)
            .ok_or_else(|| invalid("missing Cargo package metadata"))?;
        let source = package["manifest_path"]
            .as_str()
            .ok_or_else(|| invalid("missing Cargo package manifest"))?;
        let directory = Path::new(source)
            .parent()
            .ok_or_else(|| invalid("missing Cargo package directory"))?;
        if package["source"].is_null() && directory.canonicalize()? == root.canonicalize()? {
            continue;
        }
        if !package["source"]
            .as_str()
            .is_some_and(|source| source.starts_with("registry+"))
            || !directory.starts_with(tools.registry_sources())
        {
            return Err(invalid("unsupported dependency source"));
        }
        let real = directory.canonicalize()?;
        if !real.starts_with(tools.registry_sources().canonicalize()?) {
            return Err(invalid("dependency source outside the Cargo registry"));
        }
        manifest.insert(format!("dependency.{id}"), tree_digest(&real)?);
    }
    Ok(())
}

fn record_platform(
    manifest: &mut BTreeMap<String, String>,
    tools: &Toolchain<'_>,
) -> io::Result<()> {
    let uname = executable("uname", tools.path())?;
    manifest.insert(
        "platform.uname".into(),
        run(tools.command(&uname).args(["-srm"]))?,
    );
    for name in ["cc", "ld"] {
        record_file(manifest, name, &executable(name, tools.path())?)?;
    }
    if env::consts::OS == "macos" {
        let xcrun = executable("xcrun", tools.path())?;
        record_file(manifest, "xcrun", &xcrun)?;
        for name in ["clang", "ld"] {
            let path = run(tools.command(&xcrun).args(["--find", name]))?;
            record_file(manifest, &format!("xcode.{name}"), Path::new(path.trim()))?;
        }
        let sdk = run(tools.command(&xcrun).arg("--show-sdk-path"))?;
        record_file(
            manifest,
            "xcode.sdk",
            &Path::new(sdk.trim()).join("SDKSettings.json"),
        )?;
        let sw_vers = executable("sw_vers", tools.path())?;
        manifest.insert("platform.build".into(), run(&mut tools.command(sw_vers))?);
    }
    Ok(())
}

fn record_verus(
    manifest: &mut BTreeMap<String, String>,
    tools: &Toolchain<'_>,
    path: &OsStr,
    host: &str,
) -> io::Result<()> {
    let verus = executable("verus", path)?;
    let directory = verus
        .parent()
        .ok_or_else(|| invalid("missing Verus release directory"))?;
    for name in ["cc", "ld", "rustc", "sh"] {
        if directory.join(name).try_exists()? {
            return Err(invalid(
                "Verus must be installed in a standalone release directory",
            ));
        }
    }
    let version: Value = serde_json::from_slice(&fs::read(directory.join("version.json"))?)?;
    let release = &version["verus"];
    let toolchain = format!("1.100.1-{host}");
    if release["version"] != proofs::VERSION
        || release["commit"] != proofs::COMMIT
        || release["profile"] != "release"
        || release["platform"]["os"] != env::consts::OS
        || release["platform"]["arch"] != env::consts::ARCH
        || !release["toolchain"]
            .as_str()
            .is_some_and(|name| name.starts_with(&toolchain))
    {
        return Err(invalid("expected the pinned native Verus release"));
    }
    for name in ["z3", "rust_verify"] {
        executable(name, directory.as_os_str())?;
    }
    for name in ["libverus_builtin.rlib", "libvstd.rlib", "vstd.vir"] {
        if !directory.join(name).is_file() {
            return Err(invalid("incomplete Verus release"));
        }
    }
    for name in ["libverus_builtin_macros", "libverus_state_machines_macros"] {
        if !directory
            .join(format!("{name}{}", env::consts::DLL_SUFFIX))
            .is_file()
        {
            return Err(invalid("incomplete Verus release"));
        }
    }
    manifest.insert(
        "verus.root".into(),
        directory.to_string_lossy().into_owned(),
    );
    manifest.insert("verus.release".into(), tree_digest(directory)?);
    let rustup = executable("rustup", path)?;
    record_file(manifest, "verus.rustup", &rustup)?;
    let mut command = Command::new(rustup);
    command
        .env_clear()
        .env("PATH", path)
        .args(["which", "--toolchain", "1.100.1", "rustc"]);
    for key in ["HOME", "RUSTUP_HOME"] {
        if let Some(value) = env::var_os(key) {
            command.env(key, value);
        }
    }
    let rustc = run(&mut command)?;
    if Path::new(rustc.trim()).canonicalize()? != tools.bin().join("rustc").canonicalize()? {
        return Err(invalid("Verus Rust toolchain differs from test toolchain"));
    }
    Ok(())
}

pub(super) fn observe(root: &Path, proofs: bool) -> io::Result<String> {
    for key in [
        "CARGO_BUILD_RUSTC",
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_RUSTFLAGS",
        "RUSTC_BOOTSTRAP",
        "LD_PRELOAD",
        "LD_AUDIT",
        "LD_LIBRARY_PATH",
        "DYLD_INSERT_LIBRARIES",
        "DYLD_LIBRARY_PATH",
        "DYLD_FRAMEWORK_PATH",
        "DYLD_FALLBACK_LIBRARY_PATH",
        "DYLD_FALLBACK_FRAMEWORK_PATH",
    ] {
        if env::var_os(key).is_some_and(|value| !value.is_empty()) {
            return Err(invalid(format!("unsupported execution override: {key}")));
        }
    }
    for (key, value) in env::vars_os() {
        let key = key.to_string_lossy();
        if key.starts_with("CARGO_TARGET_")
            && ["_LINKER", "_RUSTFLAGS", "_RUNNER"]
                .iter()
                .any(|suffix| key.ends_with(suffix))
            && !value.is_empty()
        {
            return Err(invalid(format!("unsupported execution override: {key}")));
        }
    }
    let path = env::var_os("PATH").ok_or_else(|| invalid("missing executable search path"))?;
    if env::split_paths(&path).any(|entry| !entry.is_absolute()) {
        return Err(invalid("relative executable search path"));
    }
    let tools = Toolchain::open(root)?;
    let compiler = run(tools.command("rustc").arg("-Vv"))?;
    let host = compiler
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or_else(|| invalid("missing Rust host"))?;
    let mut manifest = BTreeMap::from([
        ("os".into(), env::consts::OS.into()),
        ("arch".into(), env::consts::ARCH.into()),
        ("path".into(), digest(path.as_encoded_bytes())?),
        ("profile".into(), tools.profile()?),
        ("checks".into(), "cargo fmt --all --check; cargo test --frozen --all-targets --jobs 3 -- --format=pretty; cargo test --frozen --doc --jobs 3 -- --format=pretty; warnings and unsafe code forbidden, overflow checks enabled".into()),
    ]);
    record_toolchain(&mut manifest, &tools, host)?;
    record_dependencies(&mut manifest, &tools, root, host)?;
    record_platform(&mut manifest, &tools)?;
    if proofs {
        record_verus(&mut manifest, &tools, &path, host)?;
    }
    manifest_digest(&manifest)
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn lookup_requires_execute_access_for_the_current_user() {
        let directory = tempfile::tempdir().unwrap();
        let tool = directory.path().join("validator");
        let path = directory.path().as_os_str();
        fs::write(&tool, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            executable("validator", path).unwrap(),
            tool.canonicalize().unwrap()
        );
        let restricted = if rustix::process::geteuid().is_root() {
            0o644
        } else {
            0o655
        };
        fs::set_permissions(tool, fs::Permissions::from_mode(restricted)).unwrap();
        assert!(executable("validator", path).is_err());
    }
}

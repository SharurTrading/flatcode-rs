use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use tempfile::TempDir;

use super::snapshot::{invalid, run};

/// Use the pinned toolchain and share downloaded crates only, never Cargo configuration.
pub(super) struct Toolchain<'a> {
    root: &'a Path,
    scratch: TempDir,
    bin: PathBuf,
    path: std::ffi::OsString,
}

impl<'a> Toolchain<'a> {
    pub(super) fn open(root: &'a Path) -> io::Result<Self> {
        for key in [
            "RUSTFLAGS",
            "CARGO_ENCODED_RUSTFLAGS",
            "RUSTC",
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "RUSTDOC",
            "RUSTDOCFLAGS",
            "LD_PRELOAD",
            "DYLD_INSERT_LIBRARIES",
        ] {
            if env::var_os(key).is_some_and(|value| !value.is_empty()) {
                return Err(invalid(format!("unsupported project tool override: {key}")));
            }
        }
        for ancestor in root.canonicalize()?.ancestors() {
            for name in [
                ".cargo/config.toml",
                ".cargo/config",
                "rustfmt.toml",
                ".rustfmt.toml",
            ] {
                if ancestor.join(name).try_exists()? {
                    return Err(invalid(format!(
                        "unsupported {name} above staging directory"
                    )));
                }
            }
        }
        let scratch = tempfile::tempdir()?;
        let home = env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| env::home_dir().map(|dir| dir.join(".cargo")))
            .ok_or_else(|| invalid("cannot locate cached dependencies"))?;
        let registry = home.join("registry");
        #[cfg(unix)]
        if registry.try_exists()? {
            std::os::unix::fs::symlink(registry.canonicalize()?, scratch.path().join("registry"))?;
        }
        let bin = PathBuf::from(
            run(Command::new("rustc")
                .env_remove("LD_LIBRARY_PATH")
                .env_remove("DYLD_LIBRARY_PATH")
                .current_dir(root)
                .args(["--print", "sysroot"]))?
            .trim(),
        )
        .join("bin");
        let path = env::var_os("PATH").ok_or_else(|| invalid("missing PATH"))?;
        let path = env::join_paths(std::iter::once(bin.clone()).chain(env::split_paths(&path)))
            .map_err(io::Error::other)?;
        let tools = Self {
            root,
            scratch,
            bin,
            path,
        };
        let pin = fs::read_to_string(root.join("rust-toolchain.toml"))?;
        let version = run(tools.command("rustc").arg("-Vv"))?;
        let release = version
            .lines()
            .find_map(|line| line.strip_prefix("release: "))
            .ok_or_else(|| invalid("unknown compiler"))?;
        if !pin
            .lines()
            .any(|line| line == format!("channel = \"{release}\""))
        {
            return Err(invalid("compiler differs from pinned toolchain"));
        }
        Ok(tools)
    }

    pub(super) fn bin(&self) -> &Path {
        &self.bin
    }

    pub(super) fn path(&self) -> &OsStr {
        &self.path
    }

    pub(super) fn registry_sources(&self) -> PathBuf {
        self.scratch.path().join("registry/src")
    }

    pub(super) fn command(&self, tool: impl AsRef<Path>) -> Command {
        let mut command = Command::new(self.bin.join(tool));
        command
            .current_dir(self.root)
            .env_clear()
            .env("PATH", &self.path)
            .env("HOME", self.scratch.path())
            .env("TMPDIR", self.scratch.path())
            .env("CARGO_HOME", self.scratch.path())
            .env("CARGO_TARGET_DIR", self.scratch.path().join("target"))
            .env("RUSTC", self.bin.join("rustc"))
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTFLAGS", "-Dwarnings -Funsafe-code")
            .env("CARGO_PROFILE_TEST_OVERFLOW_CHECKS", "true");
        command
    }

    pub(super) fn cargo(&self, args: &[&str]) -> io::Result<String> {
        run(self.command("cargo").args(args))
    }

    pub(super) fn profile(&self) -> io::Result<String> {
        let compiler = run(self.command("rustc").arg("-Vv"))?;
        let formatter = run(self.command("rustfmt").arg("--version"))?;
        let cargo = self.cargo(&["-Vv"])?;
        Ok(format!(
            "Isolated Cargo home, offline dependencies, no inherited flags or wrappers.\n{compiler}{formatter}{cargo}"
        ))
    }
}

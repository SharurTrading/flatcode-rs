use std::{collections::BTreeSet, fs, io, path::Path};

use crate::{
    adapters::LocalPages,
    application::{Pages, transactions::Build},
};

pub(super) const TOKIO_DEPENDENCY: &str =
    r#"tokio = { version = "=1.54.2", features = ["macros", "rt", "sync", "time"] }"#;
pub(super) const UI_DEPENDENCY: &str = r#"eframe = { version = "=0.38.0", default-features = false, features = ["default_fonts", "glow", "x11", "wayland"] }"#;
pub(super) const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");
pub(super) const DEPENDENCIES: &str = include_str!("../../../Cargo.lock");
const VALIDATION_DEPENDENCIES: &str = include_str!("../../../validation/Cargo.lock");

/// Test libraries an architect can choose, at the versions that check the catalog.
const TEST_LIBRARIES: &[(&str, &str)] = &[
    ("bolero", r#"bolero = "=0.13.7""#),
    (
        "tokio",
        r#"tokio = { version = "=1.54.2", features = ["macros", "rt", "rt-multi-thread", "sync", "test-util", "time"] }"#,
    ),
];

/// Libraries an application can depend on without choosing a component.
const LIBRARIES: &[(&str, &str)] = &[("tokio", TOKIO_DEPENDENCY)];

pub(super) fn library(name: &str) -> io::Result<&'static str> {
    choose("libraries", LIBRARIES, name)
}

pub(super) fn test_library(name: &str) -> io::Result<&'static str> {
    choose("test_libraries", TEST_LIBRARIES, name)
}

fn choose(field: &str, choices: &[(&str, &'static str)], name: &str) -> io::Result<&'static str> {
    choices
        .iter()
        .find(|(supported, _)| *supported == name)
        .map(|(_, dependency)| *dependency)
        .ok_or_else(|| {
            let supported: Vec<_> = choices.iter().map(|(name, _)| *name).collect();
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{field}: {name} is not supported. Choose from {}",
                    supported.join(", ")
                ),
            )
        })
}

/// Locked versions for a generated app. Cargo drops the ones it does not use.
pub(super) fn versions(test_libraries: bool) -> String {
    let mut lock = DEPENDENCIES.to_owned();
    if test_libraries {
        const PACKAGE: &str = "[[package]]\n";
        let identity = |package: &str| package.lines().take(2).collect::<Vec<_>>().join("\n");
        let known: BTreeSet<_> = DEPENDENCIES.split(PACKAGE).map(identity).collect();
        for package in VALIDATION_DEPENDENCIES.split(PACKAGE).skip(1) {
            if !known.contains(&identity(package)) {
                lock.push('\n');
                lock.push_str(PACKAGE);
                lock.push_str(package.trim_end());
                lock.push('\n');
            }
        }
    }
    lock
}

pub(super) fn materialize(root: &Path, build: &Build) -> io::Result<()> {
    fs::write(root.join("rust-toolchain.toml"), TOOLCHAIN)?;
    fs::write(root.join(".gitignore"), "/target\n")?;
    let src = root.join("src");
    fs::create_dir(&src)?;
    let manifest = match build {
        Build::Library(library) => super::library::materialize(&src, library)?,
        Build::Pages(names) => {
            let pages = Pages::inspect(Pages::PIN, &LocalPages).map_err(io::Error::other)?;
            fs::write(
                src.join("lib.rs"),
                pages.preview(names).map_err(io::Error::other)?,
            )?;
            "[package]\nname = \"floor_div_preview\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n".into()
        }
        Build::Application(application) => super::jobs::materialize(&src, application)?,
    };
    fs::write(root.join("Cargo.toml"), manifest)?;
    fs::write(root.join("Cargo.lock"), DEPENDENCIES)
}

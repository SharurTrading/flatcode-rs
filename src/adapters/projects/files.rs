use std::{fs, io, path::Path};

use crate::{
    adapters::LocalPages,
    application::{Pages, transactions::Build},
};

pub(super) const TOKIO_DEPENDENCY: &str =
    r#"tokio = { version = "=1.54.2", features = ["macros", "rt", "sync", "time"] }"#;
pub(super) const UI_DEPENDENCY: &str = r#"eframe = { version = "=0.38.0", default-features = false, features = ["default_fonts", "glow", "x11", "wayland"] }"#;
pub(super) const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");
pub(super) const DEPENDENCIES: &str = include_str!("../../../Cargo.lock");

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

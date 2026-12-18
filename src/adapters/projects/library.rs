use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{fs, io, path::Path};

macro_rules! modules {
    ($($pin:literal => $file:literal { $($fields:tt)* })*) => {
        &[$(($pin, include_str!($file))),*]
    };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(include!(concat!($folder, "/index.rs"))),*]
    };
}

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    const SOURCES: &[&[(&str, &str)]] = include!("../../../catalog/rust/index.rs");
    static INDEX: std::sync::LazyLock<std::collections::BTreeMap<&str, &str>> =
        std::sync::LazyLock::new(|| {
            SOURCES
                .iter()
                .flat_map(|group| group.iter().copied())
                .collect()
        });
    INDEX
        .get(pin)
        .copied()
        .ok_or_else(|| invalid(format!("no local source for {pin}")))
}

fn module(pin: &str) -> io::Result<&str> {
    let (id, _) = pin
        .split_once('@')
        .ok_or_else(|| invalid("missing version"))?;
    id.rsplit_once('.')
        .map(|(_, name)| name)
        .ok_or_else(|| invalid("missing module name"))
}

pub(super) fn materialize(src: &Path, library: &Library) -> io::Result<String> {
    let mut modules = Vec::new();
    let mut ui = false;
    for pin in library.pins() {
        let name = module(pin)?;
        let implementation = source(pin)?;
        if modules.contains(&name) {
            return Err(invalid("duplicate output module"));
        }
        fs::write(src.join(format!("{name}.rs")), implementation)?;
        modules.push(name);
        ui |= pin.starts_with("ui.egui.");
    }
    modules.sort_unstable();
    let declarations = modules
        .iter()
        .map(|name| format!("pub mod {name};"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        src.join("lib.rs"),
        format!("//! Application components.\n\n{declarations}\n"),
    )?;
    let deps = if ui { super::files::UI_DEPENDENCY } else { "" };
    Ok(format!(
        r#"[package]
name = "app_components"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
{deps}
"#
    ))
}

pub(super) fn contract_case(check: &str) -> io::Result<String> {
    let pin = check
        .strip_suffix(".contract")
        .ok_or_else(|| invalid("unsupported component check"))?;
    source(pin)?;
    Ok(format!("{}::tests::contract", module(pin)?))
}

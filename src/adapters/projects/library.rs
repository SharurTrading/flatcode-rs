use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{fs, io, path::Path};

#[derive(Clone, Copy)]
struct Source {
    implementation: &'static str,
    specification: Option<&'static str>,
}

macro_rules! specification {
    (proof: ($file:literal, $claim:literal), $($rest:tt)*) => {
        Some(include_str!($file))
    };
    ($($rest:tt)*) => {
        None
    };
}

macro_rules! modules {
    ($($pin:literal => $file:literal { $($fields:tt)* })*) => {
        &[$(($pin, Source {
            implementation: include_str!($file),
            specification: specification!($($fields)*),
        })),*]
    };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(include!(concat!($folder, "/index.rs"))),*]
    };
}

fn embedded(pin: &str) -> io::Result<Source> {
    const SOURCES: &[&[(&str, Source)]] = include!("../../../catalog/rust/index.rs");
    static INDEX: std::sync::LazyLock<std::collections::BTreeMap<&str, Source>> =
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

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    Ok(embedded(pin)?.implementation)
}

pub(super) fn specification(pin: &str) -> io::Result<Option<&'static str>> {
    Ok(embedded(pin)?.specification)
}

pub(super) fn module(pin: &str) -> io::Result<&str> {
    let (id, _) = pin
        .split_once('@')
        .ok_or_else(|| invalid("missing version"))?;
    id.rsplit_once('.')
        .map(|(_, name)| name)
        .ok_or_else(|| invalid("missing module name"))
}

pub(super) fn materialize(src: &Path, library: &Library) -> io::Result<String> {
    let mut modules = Vec::new();
    let mut dependencies = std::collections::BTreeSet::new();
    for pin in library.pins() {
        let name = module(pin)?;
        let implementation = source(pin)?;
        if modules.contains(&name) {
            return Err(invalid("duplicate output module"));
        }
        fs::write(src.join(format!("{name}.rs")), implementation)?;
        if let Some(specification) = specification(pin)? {
            let directory = src.with_file_name(".flatcode").join("proofs");
            fs::create_dir_all(&directory)?;
            fs::write(
                directory.join(format!("{name}.verus")),
                super::proofs::unit(implementation, specification)?,
            )?;
        }
        modules.push(name);
        if pin.starts_with("ui.egui.") {
            dependencies.insert(super::files::UI_DEPENDENCY);
        }
        if pin.starts_with("runtime.") {
            dependencies.insert(super::files::TOKIO_DEPENDENCY);
        }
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
    let deps = dependencies.into_iter().collect::<Vec<_>>().join("\n");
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

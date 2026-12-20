use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, BufReader},
};

use super::{
    files::{DEPENDENCIES, TOOLCHAIN},
    library,
    snapshot::{digest, invalid},
};
use crate::application::{
    catalog::{Item, items},
    verification::{Checks, Snapshot},
};

pub(super) fn context() -> io::Result<String> {
    let setup = [
        TOOLCHAIN,
        DEPENDENCIES,
        include_str!("../../../Cargo.toml"),
        include_str!("../../../clippy.toml"),
        include_str!("../../../check"),
        include_str!("../../../.github/workflows/ci.yml"),
        include_str!("../../../tools/index_catalog.rs"),
        include_str!("../../../tools/catalog_api.rs"),
        include_str!("../../../tools/private_indexes.rs"),
        include_str!("../../../tools/check_proofs.py"),
        include_str!("../../application/catalog/library.rs"),
        include_str!("../../application/transactions/library.rs"),
        include_str!("../../application/transactions/project.rs"),
        include_str!("checks.rs"),
        include_str!("files.rs"),
        include_str!("export.rs"),
        include_str!("examples.rs"),
        include_str!("impact.rs"),
        include_str!("impact_run.rs"),
        include_str!("profile.rs"),
        include_str!("../receipts/profile.rs"),
        include_str!("cache.rs"),
        include_str!("../../application/verification/execution.rs"),
        include_str!("library.rs"),
        include_str!("proofs.rs"),
        include_str!("registry.rs"),
        include_str!("../../application/receipts/catalog.rs"),
        include_str!("snapshot.rs"),
        include_str!("toolchain.rs"),
    ];
    let bytes = serde_json::to_vec(&(env::consts::OS, env::consts::ARCH, setup))?;
    digest(bytes.as_slice())
}

fn item_examples(pin: &str) -> io::Result<Vec<String>> {
    let module = library::module(pin)?;
    let mut examples = Vec::new();
    let mut open = false;
    // Item-level examples are outside the leading module example indexed at build time.
    for (index, line) in library::source(pin)?.lines().enumerate() {
        let Some(doc) = line.trim_start().strip_prefix("///") else {
            open = false;
            continue;
        };
        if let Some(fence) = doc.trim().strip_prefix("```") {
            if !open && matches!(fence, "" | "rust") {
                let line = index.saturating_add(1);
                examples.push(format!("src/{module}.rs - item doctest (line {line})"));
            }
            open = !open;
        }
    }
    Ok(examples)
}

pub(super) fn checks(item: &Item) -> io::Result<Checks> {
    let mut tests = library::contract_cases(&format!("{}.contract", item.pin))?;
    tests.extend(item_examples(item.pin)?);
    tests.sort_unstable();
    let mut requires: Vec<_> = item
        .requires()
        .iter()
        .map(|pin| (*pin).to_owned())
        .collect();
    requires.sort_unstable();
    Ok(Checks {
        digest: library::fingerprint(item.pin)?,
        requires,
        tests,
        proofs: item.proof.into_iter().map(str::to_owned).collect(),
        benchmarks: Vec::new(),
    })
}

pub(super) fn snapshot() -> io::Result<Snapshot> {
    let mut modules = BTreeMap::new();
    for item in items() {
        if modules.insert(item.pin.to_owned(), checks(item)?).is_some() {
            return Err(invalid(format!("duplicate catalog pin {}", item.pin)));
        }
    }
    Ok(Snapshot {
        context: context()?,
        modules,
    })
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(super) fn read(path: &str) -> io::Result<Snapshot> {
    if !fs::metadata(path)?.is_file() {
        return Err(invalid("expected a catalog snapshot file"));
    }
    let prior: Snapshot = serde_json::from_reader(BufReader::new(fs::File::open(path)?))?;
    if !valid_digest(&prior.context)
        || prior.modules.iter().any(|(pin, item)| {
            !pin.split_once('@').is_some_and(|(name, version)| {
                !name.is_empty() && !version.is_empty() && !version.contains('@')
            }) || pin.chars().any(|c| c.is_control() || c.is_whitespace())
                || !valid_digest(&item.digest)
                || item.tests.is_empty()
        })
    {
        return Err(invalid("invalid catalog snapshot inputs"));
    }
    Ok(prior)
}

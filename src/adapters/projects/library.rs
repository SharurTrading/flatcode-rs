use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
    sync::LazyLock,
};

#[derive(Clone, Copy)]
struct Source {
    descriptor: &'static str,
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
            descriptor: stringify!($($fields)*),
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
    static INDEX: LazyLock<BTreeMap<&str, Option<Source>>> = LazyLock::new(|| {
        let mut index = BTreeMap::new();
        for &(key, source) in SOURCES.iter().flat_map(|group| group.iter()) {
            index
                .entry(key)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(source));
        }
        index
    });
    INDEX
        .get(pin)
        .copied()
        .flatten()
        .ok_or_else(|| invalid(format!("missing or ambiguous local source for {pin}")))
}

impl Source {
    fn fingerprint(self) -> io::Result<String> {
        // A contract can change without changing the generated Rust.
        let bytes =
            serde_json::to_vec(&(self.descriptor, self.implementation, self.specification))?;
        super::snapshot::digest(bytes.as_slice())
    }
}

pub(super) fn fingerprints(
    pins: impl Iterator<Item = &'static str>,
) -> io::Result<BTreeMap<String, String>> {
    pins.map(|pin| Ok((pin.to_owned(), fingerprint(pin)?)))
        .collect()
}

pub(super) fn fingerprint(pin: &str) -> io::Result<String> {
    embedded(pin)?.fingerprint()
}

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    Ok(embedded(pin)?.implementation)
}

struct PublicApi {
    pin: &'static str,
    text: &'static str,
    types: &'static [(&'static str, &'static str)],
}

fn public_api(pin: &str) -> io::Result<&'static PublicApi> {
    const APIS: &[PublicApi] = include!(concat!(env!("OUT_DIR"), "/catalog_api.rs"));
    APIS.binary_search_by_key(&pin, |entry| entry.pin)
        .ok()
        .and_then(|index| APIS.get(index))
        .ok_or_else(|| invalid(format!("missing public API for {pin}")))
}

// Include the shapes a caller sees across module boundaries, without listing
// every internal helper or leaking its private state.
pub(super) fn caller_api(library: &Library, root: &str) -> io::Result<String> {
    let api = public_api(root)?.text;
    let words: BTreeSet<_> = api
        .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .collect();
    let mut lines = vec![api.to_owned()];
    for pin in library.pins().filter(|&pin| pin != root) {
        let path = module(pin)?;
        for &(name, shape) in public_api(pin)?.types {
            if words.contains(name) {
                lines.push(format!("{path}::{name} → {shape}"));
            }
        }
    }
    Ok(lines.join("\n"))
}

pub(super) fn specification(pin: &str) -> io::Result<Option<&'static str>> {
    Ok(embedded(pin)?.specification)
}

// Rust's strict and reserved keywords, plus Cargo's special module paths.
const RESERVED_NAMES: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "gen", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "lib", "main", "bin",
];

pub(super) fn is_reserved(name: &str) -> bool {
    RESERVED_NAMES.contains(&name)
}

pub(super) fn is_module_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && !is_reserved(name)
}

pub(super) fn module(pin: &str) -> io::Result<&str> {
    let (id, _) = pin
        .split_once('@')
        .ok_or_else(|| invalid("missing version"))?;
    id.rsplit_once('.')
        .map(|(_, name)| name)
        .ok_or_else(|| invalid("missing module name"))
}

pub(super) fn dependencies(pins: impl Iterator<Item = &'static str>) -> BTreeSet<&'static str> {
    let mut dependencies = BTreeSet::new();
    for pin in pins {
        if pin.starts_with("ui.egui.") {
            dependencies.insert(super::files::UI_DEPENDENCY);
        }
        if pin.starts_with("runtime.") {
            dependencies.insert(super::files::TOKIO_DEPENDENCY);
        }
    }
    dependencies
}

pub(super) fn materialize(src: &Path, library: &Library) -> io::Result<String> {
    let mut modules = Vec::new();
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
    let deps = dependencies(library.pins())
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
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

pub(super) fn contract_cases(check: &str) -> io::Result<Vec<String>> {
    let pin = check
        .strip_suffix(".contract")
        .ok_or_else(|| invalid("unsupported component check"))?;
    let item = crate::application::catalog::Item::lookup(pin)
        .filter(|item| item.pin == pin && !item.tests().is_empty())
        .ok_or_else(|| invalid(format!("no required tests for {pin}")))?;
    let module = module(pin)?;
    let mut cases: Vec<_> = item
        .tests()
        .iter()
        .map(|test| format!("{module}::tests::{test}"))
        .collect();
    if let Some(line) = item.caller_example_line() {
        cases.push(format!("src/{module}.rs - {module} (line {line})"));
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_api_preserves_schedule_signatures_and_error_variants() {
        let api = public_api("data.change_schedule@0.1.0").unwrap().text;
        assert!(api.contains(
            "pub fn schedule_records<K, Inputs>(records: impl IntoIterator<Item = (K, Inputs, u64)>"
        ));
        assert!(api.contains("-> Result<Schedule<K>, ChangeScheduleError<K>> where K: Ord + Copy, Inputs: IntoIterator, Inputs::Item: Borrow<K>"));
        assert!(api.contains("pub enum ChangeScheduleError<K> { Duplicates(BTreeSet<K>), Undefined(BTreeMap<K, BTreeSet<K>>), Cycles(BTreeSet<K>), UnknownChanges(BTreeSet<K>), Missing(K), Overflow(K) }"));
        assert!(api.contains("reexports: Schedule, TaskTime"));
        assert!(!api.contains("fn record_graph"));
        assert!(!api.contains("fn affected_graph"));
        assert!(!api.contains("borrowed_rows_skip_cached_cost"));
        assert!(!api.contains("let mut durations"));
    }

    #[test]
    fn public_api_exposes_faceted_record_index_methods_and_page_fields() {
        let api = public_api("search.faceted_record_index@0.1.0")
            .unwrap()
            .text;
        assert!(api.contains("pub struct FacetedRecordIndex<T, K> { .. }"));
        assert!(api.contains("impl<T, K> Default for FacetedRecordIndex<T, K>"));
        assert!(api.contains("impl<T, K: Ord> FacetedRecordIndex<T, K>"));
        assert!(api.contains("pub fn replace(&mut self, id: u64, record: T, text: &str, tags: impl IntoIterator<Item = K>"));
        assert!(api.contains("pub fn get(&self, id: u64) -> Option<&T>"));
        assert!(api.contains("pub fn page(&self, query: &str, filters: &[Vec<K>], page: usize, size: NonZeroUsize,) -> FacetedRecordPage<'_, K>"));
        assert!(api.contains("pub counts: BTreeMap<&'a K, usize>"));
        assert!(!api.contains("records: BTreeMap"));
        assert!(!api.contains("terms: TermPostings"));
        assert!(!api.contains("tags: BTreeMap"));
        assert!(!api.contains("remove_tags"));
        assert!(!api.contains("agrees_with_direct_scan"));
    }

    #[test]
    fn changed_contract_code_or_proof_invalidates_a_module() {
        let source = embedded("data.page_range@0.1.0").unwrap();
        let expected = source.fingerprint().unwrap();
        for changed in [
            Source {
                descriptor: "different assumptions",
                ..source
            },
            Source {
                implementation: "different code",
                ..source
            },
            Source {
                specification: None,
                ..source
            },
        ] {
            assert_ne!(changed.fingerprint().unwrap(), expected);
        }
    }
}

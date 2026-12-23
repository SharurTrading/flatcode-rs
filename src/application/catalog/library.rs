use std::{collections::BTreeMap, sync::LazyLock};

use super::{
    Attribute, Availability, Boundary, Child, Completion, Constraint, Overflow, Package,
    PackageKind, PackagePin, Requirement, Slot, SlotKind, Variant,
};

struct SourceInfo {
    suite: Option<&'static str>,
    pin: &'static str,
    declarations: &'static [&'static str],
    tests: &'static [&'static str],
    caller_example: Option<(usize, &'static str)>,
}

static SOURCES: &[SourceInfo] = include!(concat!(env!("OUT_DIR"), "/catalog_index.rs"));

pub(super) fn declaring_module(name: &str) -> Option<&'static Item> {
    let mut owners = SOURCES
        .iter()
        .filter(|source| source.declarations.contains(&name));
    let first = owners.next()?;
    if owners.next().is_some() {
        return None;
    }
    Item::lookup(first.pin)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub pin: &'static str,
    source: &'static str,
    pub completion: Completion,
    pub boundary: Option<Boundary>,
    pub overflow: Option<Overflow>,
    pub proof: Option<&'static str>,
    architecture: bool,
    async_inputs: &'static [&'static str],
    pub name: &'static str,
    pub purpose: &'static str,
    pub binding: &'static str,
    pub interface: &'static str,
    pub assumption: &'static str,
    pub example: &'static str,
    requires: &'static [&'static str],
    pub(super) aliases: &'static [&'static str],
}

impl Item {
    fn source_info(&self) -> Option<&'static SourceInfo> {
        SOURCES
            .binary_search_by_key(&self.pin, |source| source.pin)
            .ok()
            .and_then(|i| SOURCES.get(i))
    }

    pub(crate) fn tests(&self) -> &'static [&'static str] {
        self.source_info().map_or(&[], |source| source.tests)
    }

    pub(crate) fn evidence(&self) -> String {
        let mut checks = vec![format!("{} tests defined", self.tests().len())];
        if let Some(suite) = self.source_info().and_then(|info| info.suite) {
            checks.push(suite.to_owned());
        }
        if self.proof.is_some() {
            checks.push("formal specification + negative control".into());
        }
        format!(
            "Catalog snapshot {} ({})",
            env!("CATALOG_SNAPSHOT"),
            checks.join(", ")
        )
    }

    pub(crate) fn declarations(&self) -> &'static [&'static str] {
        self.source_info().map_or(&[], |source| source.declarations)
    }

    pub(crate) fn caller_example(&self) -> Option<&'static str> {
        let (_, example) = self.source_info()?.caller_example?;
        let (binding, body) = example.split_once('\n')?;
        (binding == self.binding).then_some(body)
    }

    pub(crate) fn caller_example_line(&self) -> Option<usize> {
        self.source_info()?.caller_example.map(|(line, _)| line)
    }

    pub(crate) fn requires(&self) -> &'static [&'static str] {
        self.requires
    }

    pub fn id(&self) -> &'static str {
        self.pin.split_once('@').map_or(self.pin, |(id, _)| id)
    }

    pub fn lookup(query: &str) -> Option<&'static Self> {
        index().get(query).copied().flatten().map(|(_, item)| item)
    }

    pub(crate) fn proof_for(pin: &PackagePin, variant: &Variant) -> Option<&'static str> {
        let item = Self::lookup(&pin.to_string())?;
        let claim = item.proof?;
        item.package().variants.contains(variant).then_some(claim)
    }

    pub(crate) fn folder(pin: &str) -> Option<&'static str> {
        index()
            .get(pin)
            .copied()
            .flatten()
            .map(|(folder, _)| folder)
    }

    pub(crate) fn source_file(pin: &str) -> Option<String> {
        let (folder, item) = index().get(pin).copied().flatten()?;
        Some(format!("{folder}/{}", item.source))
    }

    fn child(&self, pin: &str) -> Child {
        let (id, version) = pin.split_once('@').unwrap_or((pin, ""));
        Child {
            slot: Slot {
                address: format!("{}.{id}", self.id()),
                kind: SlotKind::Architecture,
                requirements: vec![
                    Requirement::new(self.pin, Constraint::attribute(Attribute::Language, "Rust")),
                    Requirement::new(
                        self.pin,
                        Constraint::Completion(if self.async_inputs.contains(&pin) {
                            Completion::Asynchronous
                        } else {
                            Completion::Synchronous
                        }),
                    ),
                ],
            },
            pin: PackagePin::new(id, version),
            variant: "default".into(),
        }
    }

    pub fn package_pin(&self) -> PackagePin {
        let (id, version) = self.pin.split_once('@').unwrap_or((self.pin, ""));
        PackagePin::new(id, version)
    }

    pub fn package(&self) -> Package {
        let id = self.id();
        let mut facts = vec![
            Constraint::attribute(Attribute::Language, "Rust"),
            Constraint::attribute(Attribute::Capability, self.name),
            Constraint::attribute(Attribute::Interface, self.interface),
            Constraint::attribute(Attribute::Assumption, self.assumption),
            Constraint::attribute(Attribute::Contract, self.purpose),
            Constraint::Completion(self.completion),
        ];
        facts.extend(self.boundary.map(Constraint::Boundary));
        facts.extend(self.overflow.map(Constraint::Overflow));
        if id.starts_with("runtime.") {
            facts.push(Constraint::attribute(Attribute::Dependency, "tokio"));
            if self.completion == Completion::Asynchronous {
                facts.push(Constraint::attribute(Attribute::Executor, "tokio"));
            }
        }
        if id.starts_with("ui.egui.") {
            facts.push(Constraint::attribute(Attribute::Framework, "egui"));
        }
        Package {
            pin: self.package_pin(),
            kind: if self.architecture {
                PackageKind::Shape
            } else if id.starts_with("data.") {
                PackageKind::Function
            } else {
                PackageKind::Component
            },
            name: self.name.into(),
            purpose: self.purpose.into(),
            aliases: self.aliases.iter().map(|name| (*name).into()).collect(),
            examples: vec![self.example.into()],
            variants: vec![Variant {
                name: "default".into(),
                availability: Availability::LocalFixture,
                facts,
                required_children: self.requires.iter().map(|pin| self.child(pin)).collect(),
                optional_parts: Vec::new(),
                open_slots: Vec::new(),
                required_checks: vec![format!("{}.contract", self.pin)],
            }],
        }
    }
}

// Read only the descriptors. The project adapter embeds the corresponding sources.
macro_rules! modules {
    ($($pin:literal => $file:literal {
        $(proof: ($file_name:literal, $claim:literal),)?
        $(boundary: $boundary:ident,)?
        $(overflow: $overflow:ident,)?
        $(architecture: $shape:literal,)?
        $(completion: $mode:ident,)?
        $(async_inputs: $inputs:expr,)?
        binding: stringify!($head:ident $($tail:tt)+), $($fields:tt)*
    })*) => {
        &[$(Item {
            pin: $pin,
            source: $file,
            boundary: modules!(@default None $(, Some(Boundary::$boundary))?),
            overflow: modules!(@default None $(, Some(Overflow::$overflow))?),
            proof: modules!(@default None $(, Some($claim))?),
            architecture: modules!(@default false $(, $shape)?),
            completion: modules!(@default Completion::Synchronous $(, Completion::$mode)?),
            async_inputs: modules!(@default &[] $(, $inputs)?),
            // Stringifying the entire statement can wrap a long binding after its first word.
            binding: concat!(stringify!($head), " ", stringify!($($tail)+)),
            $($fields)*
        }),*]
    };
    (@default $fallback:expr) => { $fallback };
    (@default $fallback:expr, $value:expr) => { $value };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(($folder, include!(concat!($folder, "/index.rs")))),*]
    };
}

pub(super) const FOLDERS: &[(&str, &[Item])] = include!("../../../catalog/rust/index.rs");

pub(crate) fn items() -> impl Iterator<Item = &'static Item> {
    FOLDERS.iter().flat_map(|(_, items)| *items)
}

type ModuleIndex<'a> = BTreeMap<&'static str, Option<(&'a str, &'a Item)>>;

fn module_index<'a>(folders: &[(&'a str, &'a [Item])]) -> ModuleIndex<'a> {
    let mut entries = BTreeMap::new();
    for &(folder, items) in folders {
        for item in items {
            for key in [item.pin, item.id()] {
                // A bare name stops selecting a release as soon as it becomes ambiguous.
                entries
                    .entry(key)
                    .and_modify(|value| *value = None)
                    .or_insert(Some((folder, item)));
            }
        }
    }
    entries
}

fn index() -> &'static ModuleIndex<'static> {
    static INDEX: LazyLock<ModuleIndex<'static>> = LazyLock::new(|| module_index(FOLDERS));
    &INDEX
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::catalog::{Catalog, Compatibility, SearchRequest};
    use std::collections::BTreeSet;

    #[test]
    fn multiple_releases_require_a_pin_and_duplicates_never_overwrite_a_source() {
        let item = Item::lookup("data.page_range").unwrap();
        let versions = [
            Item {
                pin: "data.page_range@0.0.9",
                ..*item
            },
            Item { ..*item },
        ];
        let index = module_index(&[("pages", &versions)]);
        assert_eq!(index[item.id()], None);
        for version in &versions {
            assert_eq!(index[version.pin], Some(("pages", version)));
        }
        let duplicate = module_index(&[("one", &versions), ("two", &versions)]);
        assert_eq!(duplicate[item.pin], None);
        assert_eq!(duplicate[item.id()], None);
    }

    #[test]
    fn caller_examples_start_with_the_catalog_import() {
        for item in items() {
            if item.caller_example_line().is_some() {
                assert!(
                    item.caller_example().is_some_and(|s| !s.trim().is_empty()),
                    "{} must show the catalog import and a caller example",
                    item.pin
                );
            }
        }
    }

    #[test]
    fn every_module_resolves_with_declared_completion_and_unique_source() {
        let catalog = Catalog::pilot().expect("valid catalog");
        let mut names = BTreeSet::new();
        for item in items() {
            let name = item.id().rsplit('.').next().expect("module stem");
            assert!(names.insert(name), "duplicate module stem {name}");
            for input in item.async_inputs {
                assert!(item.requires.contains(input), "{} omits {input}", item.pin);
            }
            assert!(
                !item.architecture || !item.requires.is_empty(),
                "{}",
                item.pin
            );
            let report = catalog.search(&SearchRequest::new(item.pin));
            let [result] = report.results.as_slice() else {
                panic!("expected exactly one module for {}", item.pin)
            };
            assert_eq!(result.compatibility, Compatibility::Compatible, "{report}");
            assert!(result.open_slots.is_empty(), "{}", item.pin);
        }
    }
}

use std::{collections::BTreeMap, sync::LazyLock};

use super::{
    Attribute, Availability, Boundary, Child, Completion, Constraint, Overflow, Package,
    PackageKind, PackagePin, Requirement, Slot, SlotKind, Variant,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub pin: &'static str,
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
    pub fn id(&self) -> &'static str {
        self.pin.split_once('@').map_or(self.pin, |(id, _)| id)
    }

    pub fn lookup(query: &str) -> Option<&'static Self> {
        index().get(query).map(|(_, item)| *item)
    }

    pub(crate) fn proof_for(pin: &PackagePin, variant: &Variant) -> Option<&'static str> {
        let item = Self::lookup(&pin.to_string())?;
        let claim = item.proof?;
        item.package().variants.contains(variant).then_some(claim)
    }

    pub(crate) fn folder(pin: &str) -> Option<&'static str> {
        index().get(pin).map(|(folder, _)| *folder)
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
        binding: $binding:expr, $($fields:tt)*
    })*) => {
        &[$(Item {
            pin: $pin,
            boundary: modules!(@default None $(, Some(Boundary::$boundary))?),
            overflow: modules!(@default None $(, Some(Overflow::$overflow))?),
            proof: modules!(@default None $(, Some($claim))?),
            architecture: modules!(@default false $(, $shape)?),
            completion: modules!(@default Completion::Synchronous $(, Completion::$mode)?),
            async_inputs: modules!(@default &[] $(, $inputs)?),
            binding: $binding,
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

pub(super) fn items() -> impl Iterator<Item = &'static Item> {
    FOLDERS.iter().flat_map(|(_, items)| *items)
}

type ModuleIndex = BTreeMap<&'static str, (&'static str, &'static Item)>;

fn index() -> &'static ModuleIndex {
    static INDEX: LazyLock<ModuleIndex> = LazyLock::new(|| {
        FOLDERS
            .iter()
            .flat_map(|&(folder, items)| {
                items
                    .iter()
                    .flat_map(move |item| [(item.pin, (folder, item)), (item.id(), (folder, item))])
            })
            .collect()
    });
    &INDEX
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::catalog::{Catalog, Compatibility, SearchRequest};
    use std::collections::BTreeSet;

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

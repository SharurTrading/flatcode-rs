use std::{collections::BTreeMap, sync::LazyLock};

use super::{
    Attribute, Availability, Child, Completion, Constraint, Package, PackageKind, PackagePin,
    Requirement, Slot, SlotKind, Variant,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub pin: &'static str,
    pub name: &'static str,
    pub purpose: &'static str,
    pub binding: &'static str,
    pub interface: &'static str,
    pub assumption: &'static str,
    pub example: &'static str,
    requires: &'static [&'static str],
    aliases: &'static [&'static str],
}

impl Item {
    pub fn id(&self) -> &'static str {
        self.pin.split_once('@').map_or(self.pin, |(id, _)| id)
    }

    pub fn lookup(query: &str) -> Option<&'static Self> {
        index().get(query).map(|(_, item)| *item)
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
                    Requirement::new(self.pin, Constraint::Completion(Completion::Synchronous)),
                ],
            },
            pin: PackagePin::new(id, version),
            variant: "default".into(),
        }
    }

    pub fn package(&self) -> Package {
        let (id, version) = self.pin.split_once('@').unwrap_or((self.pin, ""));
        let mut facts = vec![
            Constraint::attribute(Attribute::Language, "Rust"),
            Constraint::attribute(Attribute::Capability, self.name),
            Constraint::attribute(Attribute::Interface, self.interface),
            Constraint::attribute(Attribute::Assumption, self.assumption),
            Constraint::attribute(Attribute::Contract, self.purpose),
            Constraint::Completion(Completion::Synchronous),
        ];
        if id.starts_with("ui.egui.") {
            facts.push(Constraint::attribute(Attribute::Framework, "egui"));
        }
        Package {
            pin: PackagePin::new(id, version),
            kind: if id.starts_with("data.") {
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
    ($($pin:literal => $file:literal { $($fields:tt)* })*) => {
        &[$(Item { pin: $pin, $($fields)* }),*]
    };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(($folder, include!(concat!($folder, "/index.rs")))),*]
    };
}

const FOLDERS: &[(&str, &[Item])] = include!("../../../catalog/rust/index.rs");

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

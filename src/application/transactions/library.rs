use std::collections::BTreeSet;

use crate::application::catalog::{
    Availability, Catalog, Compatibility, Item, SearchRequest, Variant,
};

use super::{Build, ProjectStore, ProjectTools, Resolution, SelectionError};

/// Explicit components and their resolved local dependencies.
#[derive(Debug, PartialEq, Eq)]
pub struct Library {
    pub(super) primary: &'static Item,
    additional: Vec<&'static Item>,
    dependencies: BTreeSet<&'static str>,
}

impl Library {
    pub(super) fn select(primary: &'static Item, args: &[String]) -> Result<Self, SelectionError> {
        let mut additional = Vec::new();
        for pair in args.chunks(2) {
            let [flag, query] = pair else {
                return Err(SelectionError("expected --with COMPONENT"));
            };
            if flag != "--with" {
                return Err(SelectionError("expected --with COMPONENT"));
            }
            let item = Item::lookup(query)
                .ok_or(SelectionError("unknown or incompatible library component"))?;
            if item == primary || additional.contains(&item) {
                return Err(SelectionError("duplicate library component"));
            }
            additional.push(item);
        }
        additional.sort_unstable_by_key(|item| item.pin);
        let catalog = Catalog::pilot().map_err(|_| SelectionError("invalid catalog"))?;
        let roots = std::iter::once(primary).chain(additional.iter().copied());
        let mut dependencies = BTreeSet::new();
        for root in roots.clone() {
            dependencies.extend(Self::resolve(&catalog, root.pin)?);
        }
        for root in roots {
            dependencies.remove(root.pin);
        }
        Ok(Self {
            primary,
            additional,
            dependencies,
        })
    }

    fn resolve(catalog: &Catalog, pin: &str) -> Result<Vec<&'static str>, SelectionError> {
        let report = catalog.search(&SearchRequest::new(pin));
        let [result] = report.results.as_slice() else {
            return Err(SelectionError("missing or ambiguous component"));
        };
        if result.compatibility != Compatibility::Compatible || !result.open_slots.is_empty() {
            return Err(SelectionError("incomplete or incompatible module graph"));
        }
        checked_module(pin, result.variant)?;
        result
            .required_children
            .iter()
            .map(|part| {
                let variant = part
                    .variant
                    .ok_or(SelectionError("missing required module"))?;
                checked_module(&part.child.pin.to_string(), variant)
            })
            .collect()
    }

    /// A single explicit request can preview its source even when it imports siblings.
    #[must_use]
    pub fn preview_pin(&self) -> Option<&'static str> {
        self.additional.is_empty().then_some(self.primary.pin)
    }

    /// Caller imports for explicit selections. Internal dependencies stay in the library.
    pub(crate) fn imports(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.primary)
            .chain(self.additional.iter().copied())
            .map(|item| item.binding)
    }

    /// Explicit components first, followed by shared dependencies in pin order.
    pub fn pins(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.primary.pin)
            .chain(self.additional.iter().map(|item| item.pin))
            .chain(self.dependencies.iter().copied())
    }

    pub(super) fn parameters(&self) -> Vec<String> {
        self.additional
            .iter()
            .flat_map(|item| ["--with".into(), item.pin.into()])
            .collect()
    }

    pub(super) fn composition(&self) -> Resolution {
        Resolution {
            components: self.pins().map(|pin| format!("{pin}#default")).collect(),
            checks: self.pins().map(|pin| format!("{pin}.contract")).collect(),
            pending_review: self
                .pins()
                .filter(|pin| pin.starts_with("ui.egui."))
                .map(|pin| format!("{pin} appearance in the consuming app"))
                .collect(),
        }
    }
}

// The local runner has exactly one contract entry point per embedded module.
fn checked_module(pin: &str, variant: &Variant) -> Result<&'static str, SelectionError> {
    let item = Item::lookup(pin)
        .filter(|item| item.pin == pin)
        .ok_or(SelectionError("unsupported local module version"))?;
    if variant.name != "default"
        || variant.availability != Availability::LocalFixture
        || variant.required_checks != [format!("{pin}.contract")]
    {
        return Err(SelectionError("unsupported module variant or checks"));
    }
    Ok(item.pin)
}

/// Run the selected modules' local checks without installing a project.
///
/// # Errors
/// Returns any staging, compilation or required check failure.
pub fn verify_module<T: ProjectTools>(
    tools: &T,
    library: Library,
) -> Result<String, <T::Stage as ProjectStore>::Failure> {
    let pins = library.pins().collect::<Vec<_>>().join(", ");
    let mut stage = tools.stage(&Build::Library(library))?;
    stage.validate()?;
    Ok(format!(
        "Passed local module checks for {pins}. No certification or application-level acceptance."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_cycles_and_unknown_checks_cannot_be_installed() {
        let root = "data.current_records@0.1.0";
        let parent = Item::lookup(root).expect("component").package();
        let leaf = Item::lookup("data.latest_by_key")
            .expect("dependency")
            .package();
        let resolves = |packages: &[_]| {
            Library::resolve(&Catalog::new(packages).expect("catalog"), root).is_ok()
        };
        assert!(!resolves(std::slice::from_ref(&parent)));
        assert!(resolves(&[parent.clone(), leaf.clone()]));
        let mut cycle = parent.clone();
        cycle.variants[0].required_children[0].pin = parent.pin.clone();
        assert!(!resolves(&[cycle, leaf.clone()]));
        let mut unsupported = leaf;
        unsupported.variants[0]
            .required_checks
            .push("unknown".into());
        assert!(!resolves(&[parent.clone(), unsupported.clone()]));
        unsupported.variants[0].required_checks.clear();
        assert!(!resolves(&[parent, unsupported]));
    }
}

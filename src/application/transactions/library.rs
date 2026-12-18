use std::collections::BTreeSet;

use crate::application::catalog::{Catalog, Compatibility, Item, SearchRequest};

use super::{Build, ProjectStore, ProjectTools, Resolution, SelectionError};

/// One or more independent components in a project, with exact local versions.
#[derive(Debug, PartialEq, Eq)]
pub struct Library {
    pub(super) primary: &'static Item,
    additional: Vec<&'static Item>,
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
        Ok(Self {
            primary,
            additional,
        })
    }

    /// Components in canonical order with the primary selection first.
    pub fn pins(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.primary.pin).chain(self.additional.iter().map(|item| item.pin))
    }

    pub(super) fn parameters(&self) -> Vec<String> {
        self.additional
            .iter()
            .flat_map(|item| ["--with".into(), item.pin.into()])
            .collect()
    }

    pub(super) fn resolve(&self, catalog: &Catalog) -> Result<Resolution, SelectionError> {
        let mut components = Vec::new();
        let mut checks = BTreeSet::new();
        let mut pending_review = BTreeSet::new();
        for pin in self.pins() {
            let report = catalog.search(&SearchRequest::new(pin));
            let [result] = report.results.as_slice() else {
                return Err(SelectionError("missing or ambiguous component"));
            };
            if result.compatibility != Compatibility::Compatible
                || !result.required_children.is_empty()
                || !result.open_slots.is_empty()
                || result.variant.required_checks.is_empty()
            {
                return Err(SelectionError(
                    "expected a self-contained component with required checks",
                ));
            }
            components.push(format!("{pin}#{}", result.variant.name));
            checks.extend(result.variant.required_checks.iter().cloned());
            if pin.starts_with("ui.egui.") {
                pending_review.insert(format!("{pin} appearance in the consuming app"));
            }
        }
        Ok(Resolution {
            components,
            checks,
            pending_review,
        })
    }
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

use std::collections::BTreeSet;

use crate::application::{catalog::Item, transactions::Build};

/// Keep the architect's order and limit the brief to explicit selections.
/// A dependency can be shared internally without becoming a caller interface.
pub(crate) fn feature_modules(
    build: &Build,
    requested: &[String],
) -> Result<Vec<&'static Item>, &'static str> {
    let Build::Library(library) = build else {
        return Err("expected an assembled module library");
    };
    if requested.is_empty() {
        return Err("specify at least one module assigned to this feature");
    }
    let mut seen = BTreeSet::new();
    requested
        .iter()
        .map(|name| {
            let module = library
                .roots()
                .find(|item| name == item.pin || name == item.id())
                .ok_or("module or version outside the explicit selections of this library")?;
            if !seen.insert(module.pin) {
                return Err("duplicate feature module");
            }
            Ok(module)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_internal_child_requires_explicit_selection_before_handoff() {
        let worker = "backend.tracked_worker";
        let child = "backend.serial_worker";
        let library = Build::select(worker, &[]).unwrap();
        assert!(feature_modules(&library, &[child.into()]).is_err());
        let exposed = Build::select(worker, &["--with".into(), child.into()]).unwrap();
        let selected = feature_modules(&exposed, &[child.into(), worker.into()]).unwrap();
        assert_eq!(selected[0].id(), child);
        assert_eq!(selected[1].id(), worker);
    }

    #[test]
    fn a_missing_version_or_duplicate_invalidates_the_whole_handoff() {
        let library = Build::select("backend.tracked_worker", &[]).unwrap();
        for invalid in [
            "backend.tracked_worker@0.1.0",
            "backend.tracked_worker@9",
            "storage.publish_bytes",
        ] {
            assert!(
                feature_modules(&library, &["backend.tracked_worker".into(), invalid.into()])
                    .is_err()
            );
        }
        assert!(feature_modules(&library, &[]).is_err());
        let binding = Build::select("numeric.floor_div", &[]).unwrap();
        assert!(feature_modules(&binding, &["numeric.floor_div".into()]).is_err());
    }
}

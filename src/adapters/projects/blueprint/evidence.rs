//! Reuse only a completed scaffold run under the same local tool and input profile.

use std::{collections::BTreeSet, io, path::Path};

use super::super::{
    cache::{Slot, fingerprint},
    impact, library, profile,
    snapshot::{invalid, inventory},
};
use super::render::Project;
use crate::application::{
    blueprint::{Delivery, ResolvedBlueprint},
    verification::CheckMode,
};

pub(super) struct Evidence {
    slot: Slot,
    inputs: String,
    passed: BTreeSet<String>,
    pub reused: bool,
}

fn observe(resolved: &ResolvedBlueprint, project: &Project, root: &Path) -> io::Result<String> {
    fingerprint(&(
        impact::context()?,
        include_str!("evidence.rs"),
        library::fingerprints(resolved.library())?,
        &project.required,
        inventory(root)?,
        profile::blueprint(root)?,
    ))
}

pub(super) fn open(
    resolved: &ResolvedBlueprint,
    delivery: Delivery<'_>,
) -> io::Result<Option<Slot>> {
    let mode = match delivery {
        Delivery::Task(_) | Delivery::Show(_) | Delivery::Verify(_) | Delivery::Preview => {
            return Ok(None);
        }
        Delivery::Fresh => CheckMode::Fresh,
        Delivery::Reuse => CheckMode::Reuse,
    };
    Slot::open(
        "blueprint-v1",
        &fingerprint(&resolved.design().project)?,
        mode,
    )
}

pub(super) fn validate(
    slot: Slot,
    resolved: &ResolvedBlueprint,
    project: &Project,
    root: &Path,
) -> io::Result<Evidence> {
    let inputs = observe(resolved, project, root)?;
    let prior = slot
        .load(&inputs)?
        .and_then(|bytes| serde_json::from_slice::<BTreeSet<String>>(&bytes).ok())
        .filter(|passed| project.required.is_subset(passed));
    let reused = prior.is_some();
    let passed = match prior {
        Some(passed) => passed,
        None => super::delivery::check(project, root, &[])?,
    };
    if inputs != observe(resolved, project, root)? {
        return Err(invalid(
            "scaffold validation inputs changed during execution",
        ));
    }
    Ok(Evidence {
        slot,
        inputs,
        passed,
        reused,
    })
}

impl Evidence {
    pub fn count(&self) -> usize {
        self.passed.len()
    }

    pub fn publish(self) -> io::Result<()> {
        self.slot
            .commit(&self.inputs, &serde_json::to_vec(&self.passed)?)
    }
}

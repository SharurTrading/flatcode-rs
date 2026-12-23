//! Keep the architect's chosen components visible to coders and reviewers.
use super::render::Files;
use crate::{
    adapters::projects::library, application::catalog::Item, domain::blueprint::Blueprint,
};
use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

fn chosen(plan: &Blueprint) -> impl Iterator<Item = &'static Item> {
    plan.components.iter().filter_map(|pin| Item::lookup(pin))
}

pub(super) fn guidance(plan: &Blueprint) -> String {
    let mut text = String::new();
    for item in chosen(plan) {
        if text.is_empty() {
            text.push_str("\nTested components chosen for this app. Call one instead of rewriting it when it matches the rule:");
        }
        let binding = item
            .binding
            .replace("app_components::", "crate::patterns::");
        let _ = write!(text, "\n{binding}\n{}\n{}", item.interface, item.assumption);
    }
    text
}

fn application_source(
    directory: &Path,
    generated: &BTreeSet<PathBuf>,
    text: &mut String,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            application_source(&path, generated, text)?;
        } else if path.extension().is_some_and(|kind| kind == "rs") && !generated.contains(&path) {
            text.push_str(&fs::read_to_string(path)?);
        }
    }
    Ok(())
}

/// Name chosen components that no application file mentions. A mention is a lead, not proof of use.
pub(super) fn unmentioned(plan: &Blueprint, managed: &Files, root: &Path) -> io::Result<String> {
    let generated = managed.keys().map(|path| root.join(path)).collect();
    let mut application = String::new();
    application_source(&root.join("src"), &generated, &mut application)?;
    let mut names = Vec::new();
    for item in chosen(plan) {
        let name = library::module(item.pin)?;
        if !application.contains(name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        return Ok(String::new());
    }
    let names = names.join(", ");
    Ok(format!(
        "\nChosen components the application never mentions: {names}."
    ))
}

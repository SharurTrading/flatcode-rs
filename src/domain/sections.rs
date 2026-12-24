//! Place command handlers and shared functions in the modules the architect named.
use super::blueprint::Blueprint;
use serde::{Deserialize, Deserializer, de::Error as _};
use std::collections::BTreeMap;

/// Module paths such as `stays/booking`, each with its functions in reading order.
pub(crate) type Sections = BTreeMap<String, Vec<String>>;

#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    File(Vec<String>),
    Folder(BTreeMap<String, Entry>),
}

fn collect(path: String, entry: Entry, files: &mut Sections) -> Result<(), String> {
    match entry {
        Entry::File(functions) if !functions.is_empty() => {
            files.insert(path, functions);
        }
        Entry::Folder(entries) if !entries.is_empty() => {
            for (name, entry) in entries {
                collect(format!("{path}/{name}"), entry, files)?;
            }
        }
        _ => return Err(format!("sections.{path}: name at least one command")),
    }
    Ok(())
}

pub(super) fn read<'de, D: Deserializer<'de>>(input: D) -> Result<Sections, D::Error> {
    let mut files = Sections::new();
    for (name, entry) in BTreeMap::<String, Entry>::deserialize(input)? {
        collect(name, entry, &mut files).map_err(D::Error::custom)?;
    }
    Ok(files)
}

impl Blueprint {
    pub(super) fn check_sections(&self) -> Result<(), String> {
        let mut owners = BTreeMap::new();
        for (section, functions) in &self.sections {
            for name in functions {
                let handled = self.commands.contains_key(name)
                    || (self.queries.contains_key(name) && !self.views.contains_key(name));
                if !handled && !self.helpers.contains_key(name) {
                    return Err(format!("sections.{section}: {name} has no handler"));
                }
                if let Some(owner) = owners.insert(name, section) {
                    return Err(format!("sections.{section}: {name} is already in {owner}"));
                }
            }
        }
        for name in self.helpers.keys() {
            if self.commands.contains_key(name) || self.queries.contains_key(name) {
                return Err(format!("helpers.{name}: a command already has this name"));
            }
            if !owners.contains_key(name) {
                return Err(format!("helpers.{name}: list it in a section"));
            }
        }
        Ok(())
    }

    pub(crate) fn section(&self, function: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|(_, functions)| functions.iter().any(|name| name == function))
            .map(|(section, _)| section.as_str())
    }

    /// Shared functions a module may call, which are those in its own folder or above it.
    pub(crate) fn helpers_for(&self, module: &str) -> impl Iterator<Item = (&str, &str, &str)> {
        self.helpers.iter().filter_map(move |(name, signature)| {
            let home = self.section(name)?;
            let visible = home.rsplit_once('/').is_none_or(|(folder, _)| {
                module
                    .strip_prefix(folder)
                    .is_some_and(|rest| rest.starts_with('/'))
            });
            visible.then_some((home, name.as_str(), signature.as_str()))
        })
    }
}

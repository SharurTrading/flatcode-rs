//! Group command handlers into the module that owns their part of the app.
use super::blueprint::Blueprint;
use std::collections::BTreeMap;

impl Blueprint {
    pub(super) fn check_sections(&self) -> Result<(), String> {
        let mut owners = BTreeMap::new();
        for (section, handlers) in &self.sections {
            if handlers.is_empty() {
                return Err(format!("sections.{section}: name at least one command"));
            }
            for name in handlers {
                let handled = self.commands.contains_key(name)
                    || (self.queries.contains_key(name) && !self.views.contains_key(name));
                if !handled {
                    return Err(format!("sections.{section}: {name} has no handler"));
                }
                if let Some(owner) = owners.insert(name, section) {
                    return Err(format!("sections.{section}: {name} is already in {owner}"));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn section(&self, handler: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|(_, handlers)| handlers.iter().any(|name| name == handler))
            .map(|(section, _)| section.as_str())
    }
}

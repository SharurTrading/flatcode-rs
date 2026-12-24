//! Compare the architect's examples with the commands they should exercise.
use super::blueprint::Blueprint;
use std::collections::BTreeSet;

impl Blueprint {
    pub(super) fn check_rules(&self) -> Result<(), String> {
        for (name, rule) in &self.rules {
            if !self.commands.contains_key(name)
                && !self.queries.contains_key(name)
                && !self.helpers.contains_key(name)
            {
                return Err(format!("rules.{name}: expected a command, query or helper"));
            }
            if rule.trim().is_empty() || rule.contains(['\n', '\r']) {
                return Err(format!("rules.{name}: write one line"));
            }
        }
        Ok(())
    }

    /// Names still needing a business rule.
    pub(crate) fn unruled(&self) -> Vec<&str> {
        if self.tables.is_empty() {
            return Vec::new();
        }
        let mut names = Vec::new();
        names.extend(
            self.commands
                .keys()
                .filter(|name| !self.rules.contains_key(*name))
                .map(String::as_str),
        );
        names.extend(
            self.queries
                .keys()
                .filter(|name| !self.views.contains_key(*name) && !self.rules.contains_key(*name))
                .map(String::as_str),
        );
        names.extend(
            self.helpers
                .keys()
                .filter(|name| !self.rules.contains_key(*name))
                .map(String::as_str),
        );
        names
    }

    /// Commands whose scenarios never show them accepted, then never refused by their own rule.
    pub(crate) fn scenario_gaps(&self) -> [Vec<&str>; 2] {
        let mut accepted = BTreeSet::new();
        let mut refused = BTreeSet::new();
        for [line, reply] in self.scenarios.values().flatten() {
            let mut words = line.split_ascii_whitespace();
            let command = words.next().unwrap_or_default().to_ascii_lowercase();
            match reply.as_str() {
                "OK" => accepted.insert(command),
                "ERR" if self.reaches_handler(&command, &words.collect::<Vec<_>>()) => {
                    refused.insert(command)
                }
                _ => false,
            };
        }
        [accepted, refused].map(|seen| {
            self.commands
                .keys()
                .filter(|name| !self.tables.is_empty() && !seen.contains(*name))
                .map(String::as_str)
                .collect()
        })
    }

    /// Whether the arguments pass every dispatcher check that needs no stored rows.
    fn reaches_handler(&self, command: &str, words: &[&str]) -> bool {
        let Some(names) = self.commands.get(command) else {
            return false;
        };
        let values: Option<Vec<u64>> = words.iter().map(|word| word.parse().ok()).collect();
        let Some(values) = values.filter(|values| values.len() == names.len()) else {
            return false;
        };
        let value = |name: &String| {
            let index = names.iter().position(|item| item == name)?;
            values.get(index).copied()
        };
        self.guards.get(command).is_none_or(|guard| {
            guard
                .positive
                .as_ref()
                .is_none_or(|arg| value(arg) != Some(0))
                && guard
                    .distinct
                    .as_ref()
                    .is_none_or(|[left, right]| value(left) != value(right))
        })
    }
}

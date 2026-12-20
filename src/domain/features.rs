//! Lower feature declarations to ordinary services before binding their dependencies.
use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::blueprint::{Blueprint, Field, Pattern, Service, Workflow};

#[derive(Debug, Deserialize)]
#[serde(tag = "architecture", rename_all = "snake_case")]
pub(crate) enum Feature {
    Repository(Repository),
    VersionedRepository(Repository),
    DependencyScheduler(Scheduler),
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Capability {
    Search,
    Pagination,
    History,
    ChangeTracking,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Repository {
    record: String,
    key: Option<String>,
    revision: Option<String>,
    source: Option<String>,
    result: Option<String>,
    #[serde(default)]
    capabilities: Vec<Capability>,
    #[serde(default)]
    text: Vec<String>,
    policy: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scheduler {
    from: String,
    requires: Option<String>,
    policy: Option<String>,
    result: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Policy {
    pub input: String,
    pub intent: String,
    returns: Option<Field>,
}

impl Policy {
    pub fn check(&self, record: &str) -> Result<(), String> {
        if self.input != record || self.returns.is_some_and(|ty| ty != Field::Bool) {
            return Err(format!("expected input {record} and returns bool"));
        }
        if self.intent.trim().is_empty()
            || self.intent.chars().any(char::is_control)
            || self.intent.contains("```")
            || self.intent.contains("~~~")
        {
            return Err("intent must be one nonempty line of plain text".into());
        }
        Ok(())
    }
}

struct Selection {
    record: String,
    source: String,
    current: String,
}

impl Blueprint {
    pub(super) fn expand_features(&mut self) -> Result<(), String> {
        // Register all providers first so a consumer can precede its repository.
        let mut selections = BTreeMap::new();
        let mut schedulers = Vec::new();
        for (name, feature) in std::mem::take(&mut self.features) {
            if self.workflows.contains_key(&name) {
                return Err(format!("features.{name}: workflow already declared"));
            }
            let versioned = matches!(feature, Feature::VersionedRepository(_));
            let repository = match feature {
                Feature::Repository(repo) | Feature::VersionedRepository(repo) => repo,
                Feature::DependencyScheduler(schedule) => {
                    schedulers.push((name, schedule));
                    continue;
                }
            };
            let selection = repository
                .expand(self, &name, versioned)
                .map_err(|error| format!("features.{name}: {error}"))?;
            selections.insert(format!("{name}.current"), selection);
        }
        for (name, schedule) in schedulers {
            let input = selections.get(&schedule.from).ok_or_else(|| {
                format!(
                    "features.{name}.from: expected <repository>.current, got {}",
                    schedule.from
                )
            })?;
            schedule
                .expand(self, &name, input)
                .map_err(|error| format!("features.{name}: {error}"))?;
        }
        Ok(())
    }

    fn add_service(&mut self, name: String, service: Service) -> Result<(), String> {
        if self.services.contains_key(&name) {
            return Err(format!("duplicate service {name}"));
        }
        self.services.insert(name, service);
        Ok(())
    }
}

impl Repository {
    fn expand(
        self,
        plan: &mut Blueprint,
        name: &str,
        versioned: bool,
    ) -> Result<Selection, String> {
        let capabilities: BTreeSet<_> = self.capabilities.iter().copied().collect();
        if capabilities.len() != self.capabilities.len() {
            return Err("duplicate capability".into());
        }
        let search = capabilities.contains(&Capability::Search);
        let changes = capabilities.contains(&Capability::ChangeTracking);
        let history = capabilities.contains(&Capability::History);
        if !versioned && (self.revision.is_some() || history || changes) {
            return Err(
                "revision, history and change_tracking require versioned_repository".into(),
            );
        }
        if search && self.text.is_empty() {
            return Err("search requires text fields".into());
        }
        if !search
            && (!self.text.is_empty()
                || self.policy.is_some()
                || capabilities.contains(&Capability::Pagination))
        {
            return Err("text, policy and pagination require search".into());
        }
        let current = format!("current_{name}");
        let mut outputs = vec![current.clone()];
        let mut selector = Service::new(if versioned {
            Pattern::Latest
        } else {
            Pattern::Lookup
        });
        selector.record.clone_from(&self.record);
        selector.key = self.key.unwrap_or_else(|| "id".into());
        selector.revision = self.revision;
        if history || changes {
            let history_name = format!("{name}_history");
            let mut revisions = Service::new(Pattern::History);
            revisions.record.clone_from(&selector.record);
            revisions.key.clone_from(&selector.key);
            revisions.revision.clone_from(&selector.revision);
            plan.add_service(history_name.clone(), revisions)?;
            if history {
                outputs.push(history_name.clone());
            }
            if changes {
                let mut transitions = Service::new(Pattern::Changes);
                transitions.from = Some(history_name);
                let output = format!("{name}_changes");
                plan.add_service(output.clone(), transitions)?;
                outputs.push(output);
            }
        }
        plan.add_service(current.clone(), selector)?;
        if search {
            let mut index = Service::new(Pattern::Search);
            index.from = Some(current.clone());
            index.text = self.text;
            index.policy = self.policy;
            let output = format!("search_{name}");
            plan.add_service(output.clone(), index)?;
            outputs.push(output);
        }
        let source = self
            .source
            .unwrap_or_else(|| format!("{}Repository", self.record));
        let result = self
            .result
            .unwrap_or_else(|| format!("{}View", self.record));
        plan.workflows.insert(
            name.into(),
            Workflow::named(source.clone(), result, outputs),
        );
        Ok(Selection {
            record: self.record,
            source,
            current,
        })
    }
}

impl Scheduler {
    fn expand(self, plan: &mut Blueprint, name: &str, input: &Selection) -> Result<(), String> {
        let requires = if let Some(field) = self.requires {
            field
        } else {
            let fields = plan
                .records
                .get(&input.record)
                .ok_or_else(|| format!("unknown record {}", input.record))?;
            let mut candidates = ["prerequisites", "dependencies"]
                .into_iter()
                .filter(|field| fields.get(*field) == Some(&Field::Ids));
            match (candidates.next(), candidates.next()) {
                (Some(field), None) => field.into(),
                _ => return Err("set requires to the prerequisite IDs field".into()),
            }
        };
        let mut schedule = Service::new(Pattern::Schedule);
        schedule.from = Some(input.current.clone());
        schedule.policy = self.policy;
        schedule.requires = Some(requires);
        let operation = format!("schedule_{name}");
        plan.add_service(operation.clone(), schedule)?;
        let result = self
            .result
            .unwrap_or_else(|| format!("{}Plan", input.record));
        plan.workflows.insert(
            name.into(),
            Workflow::named(input.source.clone(), result, vec![operation]),
        );
        Ok(())
    }
}

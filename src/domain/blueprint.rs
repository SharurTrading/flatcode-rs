//! A typed design. Names describe the business, patterns describe behavior.
use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// An architect's declarations, checked before any component is resolved.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blueprint {
    pub(crate) project: String,
    architecture: Architecture,
    #[serde(default)]
    pub(crate) records: BTreeMap<String, BTreeMap<String, Field>>,
    #[serde(default)]
    pub(crate) services: BTreeMap<String, Service>,
    #[serde(default)]
    pub(crate) factories: BTreeMap<String, Factory>,
    #[serde(default)]
    pub(crate) components: Vec<String>,
    #[serde(default)]
    pub(crate) workflows: BTreeMap<String, Workflow>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Architecture {
    Onion,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Field {
    Text,
    U64,
    Bool,
    Ids,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Pattern {
    Latest,
    Consensus,
    Search,
    Schedule,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Service {
    #[serde(default)]
    pub(crate) record: String,
    pub(crate) pattern: Pattern,
    #[serde(default)]
    pub(crate) key: String,
    pub(crate) revision: Option<String>,
    #[serde(default)]
    pub(crate) agree: Vec<String>,
    #[serde(default)]
    pub(crate) text: Vec<String>,
    pub(crate) requires: Option<String>,
    pub(crate) from: Option<String>,
    pub(crate) policy: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Factory {
    pub(crate) record: String,
    pub(crate) capacity: usize,
    pattern: FactoryPattern,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FactoryPattern {
    BoundedQueue,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Workflow {
    pub(crate) source: String,
    pub(crate) result: String,
    pub(crate) services: Vec<String>,
}

impl Workflow {
    pub(crate) fn input<'a>(&self, plan: &'a Blueprint) -> Result<&'a str, String> {
        let mut names = BTreeSet::new();
        let mut input = None;
        for name in &self.services {
            if !names.insert(name) {
                return Err(format!("duplicate service {name}"));
            }
            let service = plan
                .services
                .get(name)
                .ok_or_else(|| format!("unknown service {name}"))?;
            if input
                .replace(service.record.as_str())
                .is_some_and(|old| old != service.record)
            {
                return Err("all services must consume the same record type".into());
            }
        }
        input.ok_or_else(|| "choose at least one service".into())
    }
}

impl Blueprint {
    pub(crate) fn bind(&mut self) -> Result<(), String> {
        let selectors: BTreeMap<_, _> = self
            .services
            .iter()
            .filter(|(_, s)| s.pattern == Pattern::Latest)
            .map(|(name, s)| (name.clone(), (s.record.clone(), s.key.clone())))
            .collect();
        for (name, service) in &mut self.services {
            if let Some(from) = &service.from {
                let (record, key) = selectors.get(from).ok_or_else(|| {
                    format!("services.{name}: expected a latest service as source, got {from}")
                })?;
                if service.record.is_empty() {
                    service.record.clone_from(record);
                }
                if service.key.is_empty() {
                    service.key.clone_from(key);
                }
                if service.key != *key || service.record != *record {
                    return Err(format!("services.{name}: {from} selects {record}.{key}"));
                }
            } else if service.record.is_empty() || service.key.is_empty() {
                return Err(format!(
                    "services.{name}: declare record and key, or select a source with from"
                ));
            }
        }

        match self.architecture {
            Architecture::Onion => self.check_bindings(),
        }
    }

    fn check_bindings(&self) -> Result<(), String> {
        if self.services.is_empty() && self.factories.is_empty() && self.components.is_empty() {
            return Err("declare at least one service, factory or component".into());
        }
        for (name, fields) in &self.records {
            if fields.is_empty() {
                return Err(format!("records.{name} has no fields"));
            }
        }
        let mut policies = BTreeMap::new();
        for (name, service) in &self.services {
            let fields = self
                .records
                .get(&service.record)
                .ok_or_else(|| format!("services.{name}: unknown record {}", service.record))?;
            service
                .check(fields)
                .map_err(|reason| format!("services.{name}: {reason}"))?;
            if let Some(policy) = &service.policy
                && let Some(previous) = policies.insert(policy, &service.record)
                && previous != &service.record
            {
                return Err(format!("policy {policy} already takes {previous}"));
            }
        }
        let mut sources = BTreeMap::new();
        let mut results = BTreeSet::new();
        for (name, flow) in &self.workflows {
            let input = flow
                .input(self)
                .map_err(|e| format!("workflows.{name}: {e}"))?;
            if sources
                .insert(&flow.source, input)
                .is_some_and(|old| old != input)
            {
                return Err(format!(
                    "source {} cannot supply two record types",
                    flow.source
                ));
            }
            if !results.insert(&flow.result) {
                return Err(format!("duplicate result {}", flow.result));
            }
        }
        for (name, factory) in &self.factories {
            if !self.records.contains_key(&factory.record) {
                return Err(format!(
                    "factories.{name}: unknown record {}",
                    factory.record
                ));
            }
            match factory.pattern {
                FactoryPattern::BoundedQueue if factory.capacity == 0 => {
                    return Err(format!("factories.{name}: capacity must be positive"));
                }
                FactoryPattern::BoundedQueue => (),
            }
        }
        Ok(())
    }
}

impl Service {
    fn check(&self, fields: &BTreeMap<String, Field>) -> Result<(), String> {
        let require = |field: &str, expected: Field| {
            if fields.get(field) == Some(&expected) {
                Ok(())
            } else {
                Err(format!(
                    "expected {}.{field} to be {expected:?}",
                    self.record
                ))
            }
        };
        require(&self.key, Field::U64)?;
        let revisioned = matches!(self.pattern, Pattern::Latest | Pattern::Consensus);
        if revisioned != self.revision.is_some()
            || (revisioned && (self.from.is_some() || self.policy.is_some()))
            || (self.pattern == Pattern::Schedule) != self.requires.is_some()
            || (self.pattern == Pattern::Search) == self.text.is_empty()
            || (self.pattern == Pattern::Consensus) == self.agree.is_empty()
        {
            return Err(match self.pattern {
                Pattern::Latest => "latest needs key and revision",
                Pattern::Consensus => "consensus needs key, revision and agree",
                Pattern::Search => "search needs key and text, with optional from and policy",
                Pattern::Schedule => {
                    "schedule needs key and requires, with optional from and policy"
                }
            }
            .into());
        }
        if let Some(revision) = &self.revision {
            require(revision, Field::U64)?;
        }
        if let Some(requires) = &self.requires {
            require(requires, Field::Ids)?;
        }
        for name in &self.text {
            require(name, Field::Text)?;
        }
        let mut seen = BTreeSet::from([&self.key]);
        for field in self.revision.iter().chain(&self.agree).chain(&self.text) {
            if !fields.contains_key(field) {
                return Err(format!("unknown field {}.{field}", self.record));
            }
            if !seen.insert(field) {
                return Err(format!("duplicate field {}.{field}", self.record));
            }
        }
        Ok(())
    }
}

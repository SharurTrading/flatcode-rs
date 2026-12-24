//! A typed design. Names describe the business, patterns describe behavior.
use std::collections::{BTreeMap, BTreeSet};

use super::features::{Feature, Policy};
use serde::Deserialize;

/// An architect's declarations, checked before any component is resolved.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blueprint {
    pub(crate) project: String,
    architecture: Architecture,
    pub(crate) console: Option<String>,
    #[serde(default)]
    pub(crate) commands: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub(crate) rules: BTreeMap<String, String>,
    #[serde(default, deserialize_with = "super::sections::read")]
    pub(crate) sections: super::sections::Sections,
    /// Shared function name to its parameters and return type.
    #[serde(default)]
    pub(crate) helpers: BTreeMap<String, String>,
    #[serde(default)]
    pub(crate) guards: BTreeMap<String, Guards>,
    #[serde(default)]
    pub(crate) views: BTreeMap<String, View>,
    #[serde(default)]
    pub(crate) defaults: BTreeMap<String, BTreeMap<String, super::contracts::Value>>,
    #[serde(default)]
    pub(crate) scenarios: BTreeMap<String, Vec<[String; 2]>>,
    #[serde(default)]
    pub(crate) tables: BTreeMap<String, Table>,
    #[serde(default)]
    pub(crate) queries: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub(super) features: BTreeMap<String, Feature>,
    #[serde(default)]
    pub(crate) policies: BTreeMap<String, Policy>,
    #[serde(default)]
    pub(crate) records: BTreeMap<String, BTreeMap<String, Field>>,
    #[serde(default)]
    pub(crate) services: BTreeMap<String, Service>,
    #[serde(default)]
    pub(crate) factories: BTreeMap<String, Factory>,
    #[serde(default)]
    pub(crate) components: Vec<String>,
    /// Libraries the application may use directly.
    #[serde(default)]
    pub(crate) libraries: std::collections::BTreeSet<String>,
    /// Libraries only the application's own tests may use.
    #[serde(default)]
    pub(crate) test_libraries: std::collections::BTreeSet<String>,
    #[serde(skip)]
    pub(crate) module_order: Vec<String>,
    #[serde(default)]
    pub(crate) modules: BTreeMap<String, super::assignments::Assignment>,
    #[serde(default)]
    pub(crate) exports: Vec<String>,
    #[serde(default)]
    pub(crate) contracts: BTreeMap<String, super::contracts::Contract>,
    #[serde(default)]
    pub(crate) workflows: BTreeMap<String, Workflow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Guards {
    pub(crate) positive: Option<String>,
    pub(crate) distinct: Option<[String; 2]>,
    pub(crate) unused: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct View {
    pub(crate) table: String,
    pub(crate) fields: Vec<String>,
    pub(crate) missing: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub(crate) record: String,
    pub(crate) keys: Vec<String>,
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

impl Field {
    fn spelling(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::U64 => "u64",
            Self::Bool => "bool",
            Self::Ids => "ids",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Pattern {
    Lookup,
    Latest,
    History,
    Changes,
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
    record: Option<String>,
    key: Option<String>,
    #[serde(default)]
    steps: BTreeMap<String, Service>,
    #[serde(default, alias = "services", deserialize_with = "listed_outputs")]
    pub(crate) outputs: Vec<String>,
}

// Only omission requests all steps. An explicit empty list must never expose a field.
fn listed_outputs<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec<String>, D::Error> {
    let names = Vec::<String>::deserialize(input)?;
    if names.is_empty() {
        return Err(serde::de::Error::custom("choose at least one output"));
    }
    Ok(names)
}

impl Workflow {
    pub(super) fn named(source: String, result: String, outputs: Vec<String>) -> Self {
        Self {
            source,
            result,
            outputs,
            record: None,
            key: None,
            steps: BTreeMap::new(),
        }
    }

    fn expand(&mut self, services: &mut BTreeMap<String, Service>) -> Result<(), String> {
        if self.steps.is_empty() {
            if self.record.is_some() || self.key.is_some() {
                return Err("record and key belong to a workflow with steps".into());
            }
            return Ok(());
        }
        let Some(record) = &self.record else {
            return Err("declare a record for the workflow steps".into());
        };
        let key = self.key.as_deref().unwrap_or("id");
        if record.is_empty() || key.is_empty() {
            return Err("record and key must both be named".into());
        }
        if self.outputs.is_empty() {
            self.outputs.extend(self.steps.keys().cloned());
        }
        let mut used = BTreeSet::new();
        for output in &self.outputs {
            let step = self
                .steps
                .get(output)
                .ok_or_else(|| format!("outputs: no step named {output}"))?;
            used.insert(output);
            used.extend(step.from.as_ref());
        }
        for (name, step) in &self.steps {
            if !used.contains(name) {
                return Err(format!(
                    "steps.{name}: return it in outputs or use it as a source"
                ));
            }
            if services.contains_key(name) {
                return Err(format!(
                    "steps.{name}: service names must be unique in the project"
                ));
            }
            if !step.record.is_empty() || !step.key.is_empty() {
                return Err(format!(
                    "steps.{name}: set record and key on the workflow only"
                ));
            }
        }
        for (name, mut step) in std::mem::take(&mut self.steps) {
            step.record.clone_from(record);
            key.clone_into(&mut step.key);
            services.insert(name, step);
        }
        Ok(())
    }

    pub(crate) fn input<'a>(&self, plan: &'a Blueprint) -> Result<&'a str, String> {
        let mut names = BTreeSet::new();
        let mut input = None;
        for name in &self.outputs {
            if !names.insert(name) {
                return Err(format!("duplicate output {name}"));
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
        input.ok_or_else(|| "choose at least one output".into())
    }
}

impl Blueprint {
    pub(crate) fn bind(&mut self) -> Result<(), String> {
        for (name, contract) in &self.contracts {
            contract
                .validate()
                .map_err(|e| format!("contracts.{name}: {e}"))?;
        }
        self.expand_features()?;
        for (name, workflow) in &mut self.workflows {
            workflow
                .expand(&mut self.services)
                .map_err(|reason| format!("workflows.{name}: {reason}"))?;
        }
        for service in self.services.values_mut() {
            if service.from.is_none() && service.key.is_empty() {
                "id".clone_into(&mut service.key);
            }
            if service.pattern.revisioned() && service.revision.is_none() {
                service.revision = Some("revision".into());
            }
        }
        self.bind_inputs()?;
        self.bind_defaults()?;
        if self.console.is_none() && (!self.commands.is_empty() || !self.queries.is_empty()) {
            return Err("commands and queries require a console".into());
        }
        if let Some(name) = &self.console
            && (!self.exports.contains(name)
                || self.contracts.contains_key(name)
                || self.contracts.contains_key("main"))
        {
            return Err("console must name a plain export and owns the main entry point".into());
        }
        for (name, rule) in &mut self.modules {
            rule.resolve_examples()
                .map_err(|e| format!("modules.{name}: {e}"))?;
        }
        self.module_order = self.order_modules()?;
        match self.architecture {
            Architecture::Onion => self.check_bindings(),
        }
    }

    fn bind_inputs(&mut self) -> Result<(), String> {
        let sources: BTreeMap<_, _> = self
            .services
            .iter()
            .filter(|(_, s)| {
                matches!(
                    s.pattern,
                    Pattern::Latest | Pattern::Lookup | Pattern::History
                )
            })
            .map(|(name, s)| (name.clone(), (s.pattern, s.record.clone(), s.key.clone())))
            .collect();
        for (name, service) in &mut self.services {
            let Some(from) = &service.from else {
                if service.pattern == Pattern::Changes {
                    return Err(format!(
                        "services.{name}: changes needs from pointing to history"
                    ));
                }
                continue;
            };
            let Some((pattern, record, key)) = sources.get(from) else {
                return Err(format!(
                    "services.{name}.from: unknown or incompatible source {from}"
                ));
            };
            match (service.pattern, *pattern) {
                (Pattern::Changes, Pattern::History)
                | (Pattern::Search | Pattern::Schedule, Pattern::Latest | Pattern::Lookup) => (),
                _ => return Err(format!("services.{name}.from: incompatible source {from}")),
            }
            if service.record.is_empty() {
                service.record.clone_from(record);
            }
            if service.key.is_empty() {
                service.key.clone_from(key);
            }
            if service.key != *key || service.record != *record {
                return Err(format!("services.{name}: {from} selects {record}.{key}"));
            }
        }
        Ok(())
    }

    fn bind_defaults(&mut self) -> Result<(), String> {
        use super::contracts::Value;
        for (name, initial) in &mut self.defaults {
            let fields = self
                .records
                .get(name)
                .ok_or_else(|| format!("defaults.{name}: unknown record"))?;
            if fields.keys().ne(initial.keys()) {
                return Err(format!(
                    "defaults.{name}: set every {name} field, or omit the section unless a missing {name} should read as these values"
                ));
            }
            for (field, value) in initial {
                let kind = fields[field];
                if kind == Field::U64 && matches!(value,Value::Text(bound) if bound=="max") {
                    *value = Value::Number(u64::MAX);
                }
                if !super::assignments::accepts(kind, value) {
                    return Err(format!("defaults.{name}.{field}: wrong field type"));
                }
            }
        }
        Ok(())
    }

    fn check_guards(&self) -> Result<(), String> {
        for (name, guard) in &self.guards {
            let args = self
                .commands
                .get(name)
                .ok_or_else(|| format!("guards.{name}: expected a write command"))?;
            if guard.positive.is_none() && guard.distinct.is_none() && guard.unused.is_none() {
                return Err(format!("guards.{name}: empty guard"));
            }
            if let Some(arg) = &guard.positive
                && !args.contains(arg)
            {
                return Err(format!("guards.{name}: unknown argument {arg}"));
            }
            if let Some([left, right]) = &guard.distinct
                && (left == right || !args.contains(left) || !args.contains(right))
            {
                return Err(format!(
                    "guards.{name}: distinct needs two different command arguments"
                ));
            }
            if let Some(table) = &guard.unused {
                let keys = &self
                    .tables
                    .get(table)
                    .ok_or_else(|| format!("guards.{name}: unknown table {table}"))?
                    .keys;
                if !keys.iter().all(|key| args.contains(key)) {
                    return Err(format!(
                        "guards.{name}: command must supply the keys of {table}"
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_tables(&self) -> Result<(), String> {
        for (name, view) in &self.views {
            let table = self
                .tables
                .get(&view.table)
                .ok_or_else(|| format!("views.{name}: unknown table"))?;
            if self.queries.get(name) != Some(&table.keys)
                || view.fields.is_empty()
                || view.missing.contains(['\n', '\r'])
            {
                return Err(format!(
                    "views.{name}: match the query to the table keys, select fields and supply a single-line missing reply"
                ));
            }
            let fields = self
                .records
                .get(&table.record)
                .ok_or_else(|| format!("views.{name}: unknown record"))?;
            if view
                .fields
                .iter()
                .any(|field| fields.get(field) != Some(&Field::U64))
            {
                return Err(format!(
                    "views.{name}: select unsigned fields from {}",
                    table.record
                ));
            }
        }
        for (name, steps) in &self.scenarios {
            if self.tables.is_empty() || steps.is_empty() {
                return Err(format!(
                    "scenarios.{name} needs tables and at least one step"
                ));
            }
            if steps
                .iter()
                .flatten()
                .any(|line| line.contains(['\n', '\r']))
            {
                return Err(format!(
                    "scenarios.{name}: use single-line inputs and replies"
                ));
            }
        }
        if !self.tables.is_empty() && self.commands.is_empty() {
            return Err("tables require a console with write commands".into());
        }
        for (name, table) in &self.tables {
            if !self.records.contains_key(&table.record) {
                return Err(format!("tables.{name}: unknown record {}", table.record));
            }
            if !(1..=2).contains(&table.keys.len())
                || table.keys.windows(2).any(|pair| pair[0] == pair[1])
            {
                return Err(format!("tables.{name}: use one or two distinct keys"));
            }
        }
        Ok(())
    }

    fn check_bindings(&self) -> Result<(), String> {
        self.check_tables()?;
        self.check_guards()?;
        self.check_rules()?;
        self.check_sections()?;
        if self.tables.is_empty()
            && self.services.is_empty()
            && self.factories.is_empty()
            && self.components.is_empty()
            && self.exports.is_empty()
        {
            return Err(
                "declare at least one service, factory, component or exported module".into(),
            );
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
        for (name, declaration) in &self.policies {
            let record = policies
                .get(name)
                .ok_or_else(|| format!("policies.{name}: no service uses this policy"))?;
            declaration
                .check(record)
                .map_err(|reason| format!("policies.{name}: {reason}"))?;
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
        for (module, contract) in &self.contracts {
            if let Some(rule) = &contract.grouped_rates {
                if !self.exports.contains(module) || contract.scheduled_total.is_some() {
                    return Err(format!(
                        "contracts.{module}: grouped rates need a dedicated export"
                    ));
                }
                rule.validate(self)
                    .map_err(|e| format!("contracts.{module}.grouped_rates: {e}"))?;
            }
        }
        for (name, total) in self.scheduled_totals() {
            total
                .validate(self)
                .map_err(|e| format!("contracts.{name}.scheduled_total: {e}"))?;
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

impl Pattern {
    fn revisioned(self) -> bool {
        matches!(self, Self::Latest | Self::History | Self::Consensus)
    }
}

impl Service {
    pub(super) fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            record: String::new(),
            key: String::new(),
            revision: None,
            from: None,
            policy: None,
            requires: None,
            text: Vec::new(),
            agree: Vec::new(),
        }
    }

    fn check(&self, fields: &BTreeMap<String, Field>) -> Result<(), String> {
        let require = |field: &str, expected: Field| {
            let Some(&actual) = fields.get(field) else {
                return Err(format!("unknown field {}.{field}", self.record));
            };
            if actual != expected {
                return Err(format!(
                    "{}.{field} is {}, expected {}",
                    self.record,
                    actual.spelling(),
                    expected.spelling()
                ));
            }
            Ok(())
        };
        require(&self.key, Field::U64)?;
        let revisioned = self.pattern.revisioned();
        if self.policy.is_some() && !matches!(self.pattern, Pattern::Search | Pattern::Schedule) {
            return Err("only search and schedule accept policy".into());
        }
        for (field, required, present) in [
            ("revision", revisioned, self.revision.is_some()),
            (
                "requires",
                self.pattern == Pattern::Schedule,
                self.requires.is_some(),
            ),
            (
                "text",
                self.pattern == Pattern::Search,
                !self.text.is_empty(),
            ),
            (
                "agree",
                self.pattern == Pattern::Consensus,
                !self.agree.is_empty(),
            ),
        ] {
            match (required, present) {
                (true, false) => return Err(format!("missing {field} for this pattern")),
                (false, true) => return Err(format!("remove {field} for this pattern")),
                _ => {}
            }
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

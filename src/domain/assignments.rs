//! A business rule has a typed boundary and examples supplied by the architect.
use super::{
    blueprint::{Blueprint, Field},
    contracts::{Value, plain},
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Assignment {
    pub responsibility: String,
    pub input: String,
    pub output: Field,
    pub charge: Option<super::charge::Charge>,
    #[serde(default)]
    pub uses: Vec<String>,
    pub examples: BTreeMap<String, Example>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Example {
    pub given: BTreeMap<String, Value>,
    pub expected: Option<Value>,
}

pub(super) fn accepts(kind: Field, value: &Value) -> bool {
    match (kind, value) {
        (Field::Bool, Value::Flag(_))
        | (Field::U64, Value::Number(_))
        | (Field::Text, Value::Text(_)) => true,
        (Field::Ids, Value::List(ids)) => ids.iter().all(|id| matches!(id, Value::Number(_))),
        _ => false,
    }
}

impl Assignment {
    pub(super) fn resolve_examples(&mut self) -> Result<(), String> {
        if let Some(charge) = &self.charge {
            for (name, example) in &mut self.examples {
                let total = charge.total(example).map_err(|e| format!("{name}: {e}"))?;
                match example.expected {
                    None => example.expected = Some(Value::Number(total)),
                    Some(Value::Number(value)) if value == total => (),
                    _ => return Err(format!("{name}: expected conflicts with charge rule")),
                }
            }
        }
        Ok(())
    }

    fn validate(&self, plan: &Blueprint) -> Result<(), String> {
        if !plain(&self.responsibility) || self.examples.is_empty() {
            return Err("provide a one-line responsibility and at least one example".into());
        }
        let fields = plan
            .records
            .get(&self.input)
            .ok_or_else(|| format!("unknown input record {}", self.input))?;
        for (case, example) in &self.examples {
            if !fields.keys().eq(example.given.keys()) {
                return Err(format!(
                    "{case}: supply exactly the fields of {}",
                    self.input
                ));
            }
            for (field, kind) in fields {
                if !accepts(*kind, &example.given[field]) {
                    return Err(format!("{case}: wrong type for {field}"));
                }
            }
            if !example
                .expected
                .as_ref()
                .is_some_and(|value| accepts(self.output, value))
            {
                return Err(format!("{case}: wrong output type"));
            }
        }
        Ok(())
    }
}

impl Blueprint {
    pub(super) fn order_modules(&self) -> Result<Vec<String>, String> {
        let mut callers: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut pending = BTreeMap::new();
        let mut ready = BTreeSet::new();
        for (name, assignment) in &self.modules {
            if self.contracts.contains_key(name) || self.exports.contains(name) {
                return Err(format!(
                    "modules.{name} already defines a public assignment"
                ));
            }
            assignment
                .validate(self)
                .map_err(|e| format!("modules.{name}: {e}"))?;
            let mut dependencies = BTreeSet::new();
            let mut prerequisites = BTreeSet::new();
            for dependency in &assignment.uses {
                if !dependencies.insert(dependency) {
                    return Err(format!("modules.{name}: duplicate dependency {dependency}"));
                }
                match dependency.split_once('.') {
                    Some(("module", key)) if self.modules.contains_key(key) => {
                        callers.entry(key).or_default().push(name);
                        prerequisites.insert(key);
                    }
                    Some(("service", key)) if self.services.contains_key(key) => (),
                    _ => return Err(format!("modules.{name}: unknown dependency {dependency}")),
                }
            }
            if prerequisites.is_empty() {
                ready.insert(name.as_str());
            }
            pending.insert(name.as_str(), prerequisites);
        }
        let mut order = Vec::new();
        while let Some(name) = ready.pop_first() {
            order.push(name.to_owned());
            for caller in callers.remove(name).unwrap_or_default() {
                let waiting = pending.get_mut(caller).ok_or("missing module")?;
                waiting.remove(name);
                if waiting.is_empty() {
                    ready.insert(caller);
                }
            }
        }
        if order.len() != self.modules.len() {
            return Err("cycle in module dependencies".into());
        }
        Ok(order)
    }
}

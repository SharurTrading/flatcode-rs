//! Bind one application calculation to scheduled records and agreed values.

use super::blueprint::{Blueprint, Field, Pattern, Service};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScheduledTotal {
    pub schedule: Output,
    pub consensus: Output,
    pub quantity: String,
    pub rate: String,
    pub accepted: String,
    pub rule: String,
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct Output {
    pub workflow: String,
    pub service: String,
}

impl TryFrom<String> for Output {
    type Error = String;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        let (workflow, service) = path.split_once('.').ok_or("use workflow.output")?;
        Ok(Self {
            workflow: workflow.into(),
            service: service.into(),
        })
    }
}

impl Output {
    fn resolve<'a>(&self, plan: &'a Blueprint, pattern: Pattern) -> Result<&'a Service, String> {
        let flow = plan
            .workflows
            .get(&self.workflow)
            .ok_or_else(|| format!("unknown workflow {}", self.workflow))?;
        plan.services
            .get(&self.service)
            .filter(|service| service.pattern == pattern && flow.outputs.contains(&self.service))
            .ok_or_else(|| {
                format!(
                    "expected a {pattern:?} output at {}.{}",
                    self.workflow, self.service
                )
            })
    }
}

impl ScheduledTotal {
    pub fn selection<'a>(&self, plan: &'a Blueprint) -> Result<&'a str, String> {
        let schedule = self.schedule.resolve(plan, Pattern::Schedule)?;
        let selection = schedule
            .from
            .as_ref()
            .ok_or("schedule needs a selection via from")?;
        let work = &self.schedule.workflow;
        if !plan.workflows[work].outputs.contains(selection) {
            return Err(format!("also expose {selection} in {work}.outputs"));
        }
        Ok(selection)
    }

    pub(super) fn validate(&self, plan: &Blueprint) -> Result<(), String> {
        let items = &plan.services[self.selection(plan)?];
        let offers = self.consensus.resolve(plan, Pattern::Consensus)?;
        if self.quantity == self.rate {
            return Err("quantity and rate need distinct field names".into());
        }
        for (service, field, kind) in [
            (items, &self.quantity, Field::U64),
            (offers, &self.rate, Field::U64),
            (offers, &self.accepted, Field::Bool),
        ] {
            let fields = &plan.records[&service.record];
            if fields.get(field) != Some(&kind)
                || *field == service.key
                || service.revision.as_ref() == Some(field)
            {
                return Err(format!(
                    "expected a {kind:?} value field for {}.{field}",
                    service.record
                ));
            }
        }
        for field in [&self.rate, &self.accepted] {
            if !offers.agree.contains(field) {
                return Err(format!(
                    "include {field} in {}.agree",
                    self.consensus.service
                ));
            }
        }
        Ok(())
    }
}

impl Blueprint {
    pub(crate) fn scheduled_totals(&self) -> impl Iterator<Item = (&str, &ScheduledTotal)> {
        self.contracts.iter().filter_map(|(name, contract)| {
            Some((name.as_str(), contract.scheduled_total.as_ref()?))
        })
    }
}

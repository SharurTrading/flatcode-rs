//! A reference for charging successive bands of usage once per group.
use super::blueprint::{Blueprint, Field, Pattern};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroupedRates {
    pub workflow: String,
    pub selection: String,
    pub entry: String,
    pub group: String,
    pub quantity: String,
    pub bands: Vec<Band>,
    pub bonus: Option<Bonus>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Band {
    through: u64,
    rate: u64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bonus {
    at: u64,
    amount: u64,
}

impl GroupedRates {
    pub(super) fn validate(&self, plan: &Blueprint) -> Result<(), String> {
        let flow = plan
            .workflows
            .get(&self.workflow)
            .ok_or("unknown workflow")?;
        let service = plan
            .services
            .get(&self.selection)
            .filter(|service| {
                service.pattern == Pattern::Latest && flow.outputs.contains(&self.selection)
            })
            .ok_or("select an exposed latest output")?;
        let fields = &plan.records[&service.record];
        if fields.values().any(|ty| *ty != Field::U64) {
            return Err("grouped rates require numeric records".into());
        }
        if self.group == self.quantity
            || [&self.group, &self.quantity].iter().any(|field| {
                !fields.contains_key(*field)
                    || *field == &service.key
                    || Some(*field) == service.revision.as_ref()
            })
        {
            return Err("group and quantity must be distinct value fields".into());
        }
        let mut previous = 0;
        for band in &self.bands {
            if band.through <= previous {
                return Err("band limits must be positive and strictly increasing".into());
            }
            previous = band.through;
        }
        if self.bands.is_empty() || self.bonus.as_ref().is_some_and(|bonus| bonus.at == 0) {
            return Err("provide bands and a positive threshold for any bonus".into());
        }
        Ok(())
    }
}

//! Compute example totals from architect-supplied fields, independently of the application.
use super::{assignments::Example, contracts::Value};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Charge {
    pub quantity: String,
    pub unit_price: String,
    pub fee: Option<u64>,
    pub waive_if: Option<String>,
}

impl Charge {
    pub(super) fn total(&self, example: &Example) -> Result<u64, String> {
        if self.quantity == self.unit_price {
            return Err("quantity and unit_price must be distinct".into());
        }
        let number = |field: &str| match example.given.get(field) {
            Some(Value::Number(value)) => Ok(*value),
            _ => Err(format!("expected a u64 field for {field}")),
        };
        let waived = match &self.waive_if {
            None => false,
            Some(_) if self.fee.is_none() => return Err("waive_if requires a fee".into()),
            Some(field) => match example.given.get(field) {
                Some(Value::Flag(value)) => *value,
                _ => return Err(format!("expected a boolean field for {field}")),
            },
        };
        let units = number(&self.quantity)?;
        let price = number(&self.unit_price)?;
        let fee = if units == 0 || waived {
            0
        } else {
            self.fee.unwrap_or_default()
        };
        let amount = u128::from(units)
            .saturating_mul(u128::from(price))
            .saturating_add(u128::from(fee));
        Ok(u64::try_from(amount).unwrap_or(u64::MAX))
    }
}

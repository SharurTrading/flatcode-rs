//! Architect-owned application obligations. A named check covers one stated outcome.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contract {
    pub responsibility: String,
    pub grouped_rates: Option<super::grouped_rates::GroupedRates>,
    pub scheduled_total: Option<super::scheduled_total::ScheduledTotal>,
    pub checks: BTreeMap<String, Check>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Check {
    pub ensures: String,
    pub kind: Kind,
    pub given: Option<Value>,
    pub expected: Option<Value>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    Example,
    Unit,
    Property,
    Overflow,
}

impl Kind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Example => "example",
            Self::Unit => "unit",
            Self::Property => "property",
            Self::Overflow => "overflow",
        }
    }
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(untagged)]
pub(crate) enum Value {
    Flag(bool),
    Number(u64),
    Text(String),
    List(Vec<Value>),
}

impl Value {
    // Empty lists have no leaf type. A nonempty sibling can still determine it.
    fn shape(&self) -> Result<String, String> {
        match self {
            Self::Flag(_) => Ok("bool".into()),
            Self::Number(_) => Ok("u64".into()),
            Self::Text(_) => Ok("text".into()),
            Self::List(items) => {
                let mut inner = String::new();
                for item in items {
                    let shape = item.shape()?;
                    if shape.starts_with(&inner) {
                        inner = shape;
                    } else if !inner.starts_with(&shape) {
                        return Err("use homogeneous lists for examples".into());
                    }
                }
                Ok(format!("[]{inner}"))
            }
        }
    }
}

impl Contract {
    pub(super) fn validate(&self) -> Result<(), String> {
        let plain = |s: &str| {
            !s.trim().is_empty()
                && !s.chars().any(char::is_control)
                && !s.contains("```")
                && !s.contains("~~~")
        };
        if !plain(&self.responsibility) || self.checks.is_empty() {
            return Err("provide a one-line responsibility and at least one check".into());
        }
        for (name, check) in &self.checks {
            if !plain(&check.ensures) {
                return Err(format!("{name}: describe the guarantee on one line"));
            }
            for value in check.given.iter().chain(&check.expected) {
                value.shape().map_err(|e| format!("{name}: {e}"))?;
            }
            let example = check.kind == Kind::Example;
            if check.given.is_some() != example || check.expected.is_some() != example {
                return Err(format!(
                    "{name}: only examples take given and expected, both required"
                ));
            }
        }
        Ok(())
    }
}

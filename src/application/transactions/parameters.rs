use std::collections::{BTreeMap, BTreeSet};

use crate::application::catalog::{ParameterKind, Recipe, Slot, SlotKind};

use super::SelectionError;

/// A pinned application with validated overrides for its declared parameters.
#[derive(Debug, PartialEq, Eq)]
pub struct Application {
    pub(crate) recipe: &'static Recipe,
    values: BTreeMap<&'static str, Value>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Milliseconds(u64),
    Text(String),
}

impl Value {
    fn canonical(&self) -> String {
        match self {
            Self::Milliseconds(ms) => ms.to_string(),
            Self::Text(text) => text.clone(),
        }
    }
}

const UNKNOWN: SelectionError = SelectionError(
    "unknown parameter for this package. Run flatcode-dev brief PACKAGE to list accepted names",
);
const ASSIGNMENT: SelectionError = SelectionError("expected --set NAME=VALUE");

impl Application {
    pub(super) fn bind(recipe: &'static Recipe, args: &[String]) -> Result<Self, SelectionError> {
        let mut values = BTreeMap::new();
        let mut fields = args.iter().map(String::as_str).peekable();
        while let Some(arg) = fields.next() {
            let (flag, input) = match arg.split_once('=') {
                Some(pair) => pair,
                None => (
                    arg,
                    fields
                        .next()
                        .filter(|v| !v.starts_with("--"))
                        .ok_or(ASSIGNMENT)?,
                ),
            };
            let (spec, input) = if flag == "--set" {
                let (name, value) = input.split_once('=').ok_or(ASSIGNMENT)?;
                (
                    recipe.parameters.iter().find(|spec| spec.key == name),
                    value,
                )
            } else {
                (
                    recipe
                        .parameters
                        .iter()
                        .find(|spec| spec.alias == Some(flag)),
                    input,
                )
            };
            let spec = spec.ok_or(UNKNOWN)?;
            if values.contains_key(spec.key) {
                return Err(SelectionError("duplicate parameter or alias"));
            }
            let value = match spec.kind {
                ParameterKind::Duration { min_ms } => {
                    let unit = fields.next_if(|next| !next.starts_with("--"));
                    let ms = milliseconds(input, unit)?;
                    if ms < min_ms {
                        return Err(SelectionError("duration below the declared minimum"));
                    }
                    Value::Milliseconds(ms)
                }
                ParameterKind::Text { max_chars } => {
                    if input.trim().is_empty()
                        || input.chars().count() > max_chars
                        || input.chars().any(char::is_control)
                    {
                        return Err(SelectionError(
                            "expected nonempty single-line text within the declared length",
                        ));
                    }
                    Value::Text(input.trim().to_owned())
                }
            };
            values.insert(spec.key, value);
        }
        Ok(Self { recipe, values })
    }

    pub(crate) fn value(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    pub(super) fn parameters(&self) -> Vec<String> {
        let mut args = Vec::new();
        for parameter in self.recipe.parameters {
            if let Some(value) = self.value(parameter.key) {
                let text = value.canonical();
                // Existing snapshots use the original flags in declaration order.
                match parameter.alias {
                    Some(flag) => args.extend([flag.into(), text]),
                    None => args.extend(["--set".into(), format!("{}={text}", parameter.key)]),
                }
            }
        }
        args
    }

    pub(super) fn resolve(
        &self,
        slots: &[&Slot],
        checks: &mut BTreeSet<String>,
        selections: &mut Vec<String>,
    ) -> Result<BTreeSet<String>, SelectionError> {
        let mut unbound = slots
            .iter()
            .map(|slot| slot.address.as_str())
            .collect::<BTreeSet<_>>();
        if unbound.len() != slots.len()
            || slots
                .iter()
                .any(|slot| slot.kind != SlotKind::Implementation)
        {
            return Err(SelectionError("unsupported or ambiguous application slot"));
        }
        for parameter in self.recipe.parameters {
            let Some(slot) = &parameter.slot else {
                continue;
            };
            if !unbound.remove(slot.address) {
                return Err(SelectionError("missing or duplicate recipe slot"));
            }
            let rule = if let Some(value) = self.value(parameter.key) {
                checks.insert(slot.check.into());
                slot.selection.replace("{value}", &value.canonical())
            } else {
                slot.fallback.to_owned()
            };
            selections.push(format!("{}={rule}", slot.address));
        }
        if !unbound.is_empty() {
            return Err(SelectionError("unbound implementation slot"));
        }
        let mut pending_review = BTreeSet::new();
        for &visual in self.recipe.visual_checks {
            if !checks.remove(visual) {
                return Err(SelectionError("missing visual review obligation"));
            }
            pending_review.insert(visual.into());
        }
        Ok(pending_review)
    }
}

const DURATION: SelectionError =
    SelectionError("expected an integer duration, e.g. 45000, 45_000 or 45s");

fn milliseconds(value: &str, unit: Option<&str>) -> Result<u64, SelectionError> {
    let raw = value.trim();
    let end = raw
        .find(|c: char| !c.is_ascii_digit() && c != '_')
        .unwrap_or(raw.len());
    let (digits, suffix) = raw.split_at(end);
    if unit.is_some_and(|unit| unit.trim().is_empty() || !suffix.is_empty()) {
        return Err(DURATION);
    }
    let unit = unit.unwrap_or_else(|| suffix.trim());
    let scale = match unit.to_ascii_lowercase().as_str() {
        "" | "ms" | "millisecond" | "milliseconds" => 1,
        "s" | "sec" | "second" | "seconds" => 1_000,
        "min" | "minute" | "minutes" => 60_000,
        _ => return Err(DURATION),
    };
    let mut groups = digits.split('_');
    let first = groups.next().ok_or(DURATION)?;
    if first.is_empty()
        || (digits.contains('_') && first.len() > 3)
        || groups.any(|group| group.len() != 3)
    {
        return Err(DURATION);
    }
    digits
        .replace('_', "")
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(scale))
        .ok_or(DURATION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_keys_work_without_legacy_flags_or_a_known_application() {
        use crate::application::catalog::Parameter;
        static RECIPE: Recipe = Recipe {
            pin: "sensor.reader@1",
            guidance: "Sample periodically.",
            visual_checks: &[],
            parameters: &[Parameter {
                key: "sample.interval",
                alias: None,
                kind: ParameterKind::Duration { min_ms: 100 },
                description: "Minimum interval.",
                default: "manual",
                example: "1s",
                slot: None,
            }],
        };
        let bind = |value: &str| Application::bind(&RECIPE, &["--set".into(), value.into()]);
        assert!(bind("sample.interval=99").is_err());
        assert!(bind("eligibility.window=1s").is_err());
        let result = bind("sample.interval=1min").expect("declared option");
        assert_eq!(result.parameters(), ["--set", "sample.interval=60000"]);
        assert_eq!(Application::bind(&RECIPE, &result.parameters()), Ok(result));
    }

    #[test]
    fn exact_durations_normalize_without_rounding_or_overflow() {
        for value in ["45000", "45_000", "45000ms", "45s", "45 seconds"] {
            assert_eq!(milliseconds(value, None), Ok(45_000));
        }
        assert_eq!(milliseconds("45", Some("sec")), Ok(45_000));
        for value in [
            "-45",
            "+5",
            "1_2",
            "_123",
            "1__000",
            "45.5s",
            "45m",
            "45,000",
            "18446744073709552s",
        ] {
            assert!(milliseconds(value, None).is_err(), "{value}");
        }
        assert!(milliseconds("45s", Some("ms")).is_err());
    }
}

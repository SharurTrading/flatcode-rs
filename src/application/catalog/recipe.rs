//! Trusted parameter declarations for embedded application recipes.

use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Recipe {
    pub pin: &'static str,
    pub guidance: &'static str,
    pub parameters: &'static [Parameter],
    pub visual_checks: &'static [&'static str],
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Parameter {
    pub key: &'static str,
    pub alias: Option<&'static str>,
    pub kind: ParameterKind,
    pub description: &'static str,
    pub default: &'static str,
    pub example: &'static str,
    pub slot: Option<SlotChoice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParameterKind {
    Duration { min_ms: u64 },
    Text { max_chars: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SlotChoice {
    pub address: &'static str,
    pub fallback: &'static str,
    pub selection: &'static str,
    pub check: &'static str,
}

impl Recipe {
    pub(crate) fn lookup(query: &str) -> Option<&'static Self> {
        super::pilot::RECIPES.iter().find(|recipe| {
            recipe.pin == query
                || recipe
                    .pin
                    .split_once('@')
                    .is_some_and(|(id, _)| id == query)
        })
    }
}

impl fmt::Display for Parameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "--set {}={} (", self.key, self.example)?;
        match self.kind {
            ParameterKind::Duration { min_ms } => {
                write!(f, "duration in ms, s or min, minimum {min_ms} ms")?;
            }
            ParameterKind::Text { max_chars } => {
                write!(f, "single-line text, 1–{max_chars} characters")?;
            }
        }
        if let Some(alias) = self.alias {
            write!(f, ", alias {alias}")?;
        }
        write!(f, "). {} Default: {}.", self.description, self.default)?;
        if let Some(slot) = &self.slot {
            write!(f, " Requires the {} check when set.", slot.check)?;
        }
        Ok(())
    }
}

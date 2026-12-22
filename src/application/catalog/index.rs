use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

use super::{Attribute, Constraint, Package, PackageKind, PackagePin};

/// A disposable index of a local catalog snapshot.
#[derive(Debug)]
pub struct Catalog {
    pub(super) packages: BTreeMap<PackagePin, Package>,
    pub(super) keywords: std::sync::OnceLock<super::keywords::Keywords>,
    pub(super) terms: BTreeMap<PackagePin, SearchTerms>,
}

/// Metadata that failed to describe an unambiguous catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogError {
    /// More than one record uses this exact identity.
    DuplicatePin(PackagePin),
    /// A record lacks its identity or contains ambiguous variant metadata.
    InvalidPackage(PackagePin),
    /// The requested target has not been described by the pilot.
    UnknownSlot(String),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicatePin(pin) => write!(f, "duplicate package pin {pin}"),
            Self::InvalidPackage(pin) => {
                write!(f, "incomplete or ambiguous package metadata for {pin}")
            }
            Self::UnknownSlot(slot) => write!(f, "unknown target slot {slot}"),
        }
    }
}

impl Error for CatalogError {}

/// Exact records touched by an incremental catalog refresh.
#[derive(Debug, PartialEq, Eq)]
pub struct ReindexReport {
    /// Pins added, changed or reindexed because a required or optional child changed.
    pub reindexed: BTreeSet<PackagePin>,
    /// Pins removed from the new snapshot.
    pub removed: BTreeSet<PackagePin>,
}

#[derive(Debug)]
pub(super) struct SearchTerms {
    primary: Vec<String>,
    weights: BTreeMap<String, usize>,
    purpose: BTreeSet<String>,
}

impl Catalog {
    /// Build an index from versioned metadata supplied by a caller.
    ///
    /// # Errors
    /// Rejects duplicate identities and malformed variant metadata.
    pub fn new(packages: &[Package]) -> Result<Self, CatalogError> {
        let packages = collect_packages(packages)?;
        let terms = packages
            .keys()
            .map(|pin| (pin.clone(), index_package(pin, &packages)))
            .collect();
        Ok(Self {
            packages,
            terms,
            keywords: std::sync::OnceLock::new(),
        })
    }

    /// Apply a new authoritative snapshot, reindexing only changed pins and their ancestors.
    ///
    /// # Errors
    /// Rejects duplicate or malformed entries before changing the existing index.
    pub fn refresh(&mut self, packages: &[Package]) -> Result<ReindexReport, CatalogError> {
        let packages = collect_packages(packages)?;
        let removed: BTreeSet<_> = self
            .packages
            .keys()
            .filter(|pin| !packages.contains_key(*pin))
            .cloned()
            .collect();
        let changed: BTreeSet<_> = packages
            .iter()
            .filter(|(pin, package)| self.packages.get(*pin) != Some(*package))
            .map(|(pin, _)| pin.clone())
            .collect();
        let mut affected: BTreeSet<_> = changed.union(&removed).cloned().collect();
        loop {
            let parents: Vec<_> = packages
                .values()
                .filter(|package| {
                    !affected.contains(&package.pin)
                        && child_pins(package).any(|pin| affected.contains(pin))
                })
                .map(|package| package.pin.clone())
                .collect();
            if parents.is_empty() {
                break;
            }
            affected.extend(parents);
        }
        for pin in &removed {
            self.terms.remove(pin);
        }
        let reindexed: BTreeSet<_> = affected.difference(&removed).cloned().collect();
        for pin in &reindexed {
            self.terms
                .insert(pin.clone(), index_package(pin, &packages));
        }
        if !affected.is_empty() {
            self.keywords.take();
        }
        self.packages = packages;
        Ok(ReindexReport { reindexed, removed })
    }
}

fn collect_packages(packages: &[Package]) -> Result<BTreeMap<PackagePin, Package>, CatalogError> {
    let mut indexed = BTreeMap::new();
    for package in packages {
        let pin = &package.pin;
        if indexed.contains_key(pin) {
            return Err(CatalogError::DuplicatePin(pin.clone()));
        }
        let mut names = BTreeSet::new();
        if pin.id.is_empty()
            || pin.id.contains('@')
            || pin.version.is_empty()
            || pin.version.contains('@')
            || package.variants.is_empty()
            || package.variants.iter().any(|variant| {
                variant.name.is_empty()
                    || !names.insert(&variant.name)
                    || variant
                        .facts
                        .iter()
                        .any(|fact| variant.facts.iter().any(|other| fact.conflicts_with(other)))
            })
        {
            return Err(CatalogError::InvalidPackage(pin.clone()));
        }
        indexed.insert(pin.clone(), package.clone());
    }
    Ok(indexed)
}

fn child_pins(package: &Package) -> impl Iterator<Item = &PackagePin> {
    package
        .variants
        .iter()
        .flat_map(|variant| {
            variant
                .required_children
                .iter()
                .chain(&variant.optional_parts)
        })
        .map(|child| &child.pin)
}

const PRIMARY_WEIGHT: usize = 16;
const DESCRIPTION_WEIGHT: usize = 8;
const CHILD_WEIGHT: usize = 2;

fn index_package(pin: &PackagePin, packages: &BTreeMap<PackagePin, Package>) -> SearchTerms {
    let mut primary = Vec::new();
    let mut descriptions = Vec::new();
    let mut purpose = BTreeSet::new();
    let mut children = BTreeSet::new();
    if let Some(package) = packages.get(pin) {
        primary.extend([normalize(&package.pin.id), normalize(&package.name)]);
        primary.extend(package.aliases.iter().map(|alias| normalize(alias)));
        for fact in package.variants.iter().flat_map(|variant| &variant.facts) {
            if let Constraint::Attribute {
                attribute: Attribute::Interface,
                value,
            } = fact
            {
                descriptions.push(normalize(value));
            }
        }
        let description = normalize(&package.purpose);
        if package.kind == PackageKind::Component {
            purpose.extend(words(&description).map(str::to_owned));
        }
        descriptions.push(description);
        descriptions.extend(package.examples.iter().map(|example| normalize(example)));
        let mut visited = BTreeSet::from([pin]);
        let mut pending: Vec<_> = child_pins(package).collect();
        while let Some(child_pin) = pending.pop() {
            if !visited.insert(child_pin) {
                continue;
            }
            if let Some(child) = packages.get(child_pin) {
                children.extend(words(&normalize(&child.name)).map(str::to_owned));
                children.extend(
                    child
                        .aliases
                        .iter()
                        .flat_map(|alias| words(alias).map(str::to_lowercase)),
                );
                pending.extend(child_pins(child));
            }
        }
    }
    // Count each term once at its strongest source, even across shared dependencies.
    let mut weights = BTreeMap::new();
    weights.extend(children.into_iter().map(|word| (word, CHILD_WEIGHT)));
    for (fields, weight) in [
        (&descriptions, DESCRIPTION_WEIGHT),
        (&primary, PRIMARY_WEIGHT),
    ] {
        for field in fields {
            weights.extend(words(field).map(|word| (word.to_owned(), weight)));
        }
    }
    SearchTerms {
        primary,
        weights,
        purpose,
    }
}

pub(super) fn normalize(text: &str) -> String {
    // The star distinguishes algorithm names such as A* from the article “a”.
    text.split(|ch: char| !ch.is_alphanumeric() && ch != '*')
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace().filter(|word| {
        !matches!(
            *word,
            "a" | "an"
                | "and"
                | "for"
                | "the"
                | "of"
                | "to"
                | "with"
                | "in"
                | "is"
                | "i"
                | "need"
                | "want"
        )
    })
}

pub(super) fn query_words(query: &str) -> BTreeSet<&str> {
    words(query).collect()
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    let suffixes = text
        .match_indices(' ')
        .map(|(i, _)| &text[i.saturating_add(1)..]);
    std::iter::once(text).chain(suffixes).any(|suffix| {
        suffix
            .strip_prefix(phrase)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

pub(super) fn request_subject(query: &str) -> &str {
    let Some(request) = ["i need ", "i want ", "give me ", "implement "]
        .iter()
        .find_map(|prefix| query.strip_prefix(prefix))
    else {
        return query;
    };
    request
        .strip_prefix("a ")
        .or_else(|| request.strip_prefix("an "))
        .unwrap_or(request)
}

impl SearchTerms {
    // Only strip engineering suffixes when the rest is a complete name or alias.
    pub(super) fn matches_name(&self, query: &str) -> bool {
        let subject = [
            " design pattern",
            " pattern",
            " s algorithm",
            " algorithm",
            " snippet",
        ]
        .iter()
        .find_map(|suffix| query.strip_suffix(suffix));
        self.primary
            .iter()
            .any(|field| field == query || Some(field.as_str()) == subject)
    }

    pub(super) fn names(&self, word: &str) -> bool {
        self.weights.get(word) == Some(&PRIMARY_WEIGHT)
    }

    // One extra word can be incidental. Two can move a workflow up in suggestions only.
    pub(super) fn names_extra_work(&self, helper: &Self, terms: &BTreeSet<&str>) -> bool {
        terms
            .iter()
            .filter(|term| self.names(term) && !helper.names(term))
            .count()
            >= 2
    }

    pub(super) fn supports_query(&self, terms: &BTreeSet<&str>, brief: bool, lead: usize) -> bool {
        let named = terms.iter().filter(|word| self.names(word)).count();
        // Prose may include unrelated application terms. Require three direct
        // matches and a lead worth at least one more direct match.
        (named != 0 && named == terms.len()) || (brief && named >= 3 && lead >= PRIMARY_WEIGHT)
    }

    // Required operations can describe part of a larger workflow.
    // Count each once at description weight, below a name on the module itself.
    pub(super) fn combined_weight(
        &self,
        terms: &BTreeSet<&str>,
        kind: PackageKind,
        required_names: impl Fn(&str) -> bool,
    ) -> usize {
        // A single shared word can bring in unrelated callers. Outside a
        // declared architecture, also require evidence from the stated purpose.
        let named = terms.iter().filter(|word| self.names(word)).count();
        let minimum = match kind {
            PackageKind::Shape if named > 0 => 2,
            PackageKind::Component if named >= 2 => {
                let described = terms
                    .iter()
                    .copied()
                    .filter(|word| self.purpose.contains(*word) && !self.names(word))
                    .count();
                if described < 2 {
                    return 0;
                }
                1
            }
            _ => return 0,
        };
        let inherited = terms
            .iter()
            .copied()
            .filter(|word| self.weights.get(*word) == Some(&CHILD_WEIGHT) && required_names(word))
            .count();
        if inherited < minimum {
            return 0;
        }
        inherited.saturating_mul(DESCRIPTION_WEIGHT - CHILD_WEIGHT)
    }

    pub(super) fn relevance(&self, query: &str, terms: &BTreeSet<&str>) -> usize {
        if terms.is_empty() || query.is_empty() {
            return 0;
        }
        let phrase: usize = if self.matches_name(query) {
            100
        } else if query.contains(' ')
            && self
                .primary
                .iter()
                .any(|field| contains_phrase(field, query))
        {
            32
        } else {
            0
        };
        terms
            .iter()
            .filter_map(|term| self.weights.get(*term))
            .fold(phrase, |score, weight| score.saturating_add(*weight))
    }
}

#[cfg(test)]
mod tests {
    use super::contains_phrase;

    #[test]
    fn phrase_bonus_requires_complete_words_at_both_ends() {
        assert!(!contains_phrase("fast planned jobs", "planned job"));
        assert!(!contains_phrase("restart job", "start job"));
        assert!(contains_phrase("restart start start", "start start"));
        assert!(contains_phrase("café sort keys daily", "sort keys"));
    }
}

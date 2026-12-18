use std::collections::{BTreeMap, BTreeSet};

use super::{Catalog, Compatibility, Item, SearchRequest, SearchResult, index, library};

impl Item {
    pub(crate) fn select(name: &str) -> Option<&'static Self> {
        if let Some(item) = Self::lookup(name) {
            return Some(item);
        }
        if name.is_empty() || name.contains(['.', '@']) {
            return None;
        }
        let name = name.strip_suffix("()").unwrap_or(name);
        let alias = name.replace('_', " ");
        let mut matches = library::items().filter(|item| {
            item.id().rsplit('.').next() == Some(name)
                || super::lookup::identifiers(item.interface).next() == Some(name)
                || item.aliases.contains(&alias.as_str())
        });
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    pub(crate) fn proof_targets() -> impl Iterator<Item = &'static str> {
        library::items()
            .filter(|item| item.proof.is_some())
            .map(Self::id)
    }

    pub(crate) fn map() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
        let mut branches = BTreeMap::<_, BTreeSet<_>>::new();
        for (folder, _) in library::FOLDERS {
            if let Some((area, path)) = folder.split_once('/') {
                branches
                    .entry(area)
                    .or_default()
                    .insert(path.split_once('/').map_or(path, |(group, _)| group));
            }
        }
        branches
    }
}

impl Catalog {
    /// Find up to four optional compositions that require this exact selection.
    /// The search retains variant and folder filters, independent of the current page.
    #[must_use]
    pub fn compositions(
        &self,
        selected: &SearchResult<'_>,
        request: &SearchRequest,
    ) -> Vec<SearchResult<'_>> {
        if selected.compatibility != Compatibility::Compatible || request.target().is_some() {
            return Vec::new();
        }
        let mut parents = request.clone();
        parents.query.clear();
        parents
            .includes
            .insert((selected.package.pin.clone(), selected.variant.name.clone()));
        parents.offset = 0;
        parents.limit = 4;
        self.search(&parents).results
    }

    /// Suggest up to two complementary modules for parts of the task not named
    /// by the selected module or its required children. Suggestions are optional.
    #[must_use]
    pub fn related(
        &self,
        selected: &SearchResult<'_>,
        request: &SearchRequest,
    ) -> Vec<SearchResult<'_>> {
        if selected.compatibility != Compatibility::Compatible || request.target().is_some() {
            return Vec::new();
        }
        let covered = std::iter::once(&selected.package.pin)
            .chain(
                selected
                    .required_children
                    .iter()
                    .map(|part| &part.child.pin),
            )
            .collect::<BTreeSet<_>>();
        let normalized = index::normalize(&request.query);
        let mut remaining = index::query_words(&normalized);
        for pin in &covered {
            if let Some(terms) = self.terms.get(pin) {
                remaining.retain(|word| !terms.names(word));
            }
        }
        if remaining.len() < 2 {
            return Vec::new();
        }
        let mut candidates = request.clone();
        candidates.query = remaining.iter().copied().collect::<Vec<_>>().join(" ");
        candidates.modules_only = true;
        candidates.limit = usize::MAX;
        candidates.offset = 0;
        let mut results = self.search(&candidates).results;
        // Distinct operations can share a term such as "deadline".
        let mut suggested = BTreeSet::new();
        let mut suggestions = Vec::new();
        for _ in 0..2 {
            let best = results
                .iter()
                .enumerate()
                .filter_map(|(position, candidate)| {
                    let pin = &candidate.package.pin;
                    if covered.contains(pin)
                        || candidate.compatibility != Compatibility::Compatible
                        || !candidate.open_slots.is_empty()
                    {
                        return None;
                    }
                    let terms = self.terms.get(pin)?;
                    let count = remaining.iter().filter(|word| terms.names(word)).count();
                    let fresh = remaining
                        .difference(&suggested)
                        .filter(|word| terms.names(word))
                        .count();
                    (count >= 2 && fresh > 0).then_some((
                        fresh,
                        count,
                        candidate.proof_available().is_some(),
                        candidate.relevance,
                        std::cmp::Reverse(position),
                    ))
                })
                .max();
            let Some((_, _, _, _, std::cmp::Reverse(position))) = best else {
                break;
            };
            let choice = results.remove(position);
            if let Some(terms) = self.terms.get(&choice.package.pin) {
                suggested.extend(remaining.iter().copied().filter(|word| terms.names(word)));
            }
            suggestions.push(choice);
        }
        suggestions
    }
}

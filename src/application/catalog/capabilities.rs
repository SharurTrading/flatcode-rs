use std::collections::{BTreeMap, BTreeSet};

use super::{
    Catalog, Compatibility, Item, PackageKind, SearchReport, SearchRequest, SearchResult, index,
    library, lookup::Lookup,
};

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
    /// Only an unambiguous match on the module's own terms can change a project.
    pub(crate) fn addition(&self, request: &SearchRequest) -> Result<&'static Item, String> {
        self.resolve_module(request, false)
    }

    pub(crate) fn select_brief(&self, request: &SearchRequest) -> Result<&'static Item, String> {
        self.resolve_module(request, true)
    }

    fn resolve_module(
        &self,
        request: &SearchRequest,
        brief: bool,
    ) -> Result<&'static Item, String> {
        let report = self.search(request);
        let Some((first, others)) = report.results.split_first() else {
            return Err(
                "no compatible module found. Try a data structure, algorithm or function name."
                    .into(),
            );
        };
        let item = Item::lookup(&first.package.pin.to_string())
            .filter(|_| {
                first.compatibility == Compatibility::Compatible && first.open_slots.is_empty()
            })
            .ok_or("no compatible module found")?;
        let normalized = index::normalize(&request.query);
        let query = index::request_subject(&normalized);
        let terms = index::query_words(query);
        let name = request.query.trim();
        let symbol = name.strip_suffix("()").unwrap_or(name);
        let exact =
            Item::select(name) == Some(item) || library::declaring_module(symbol) == Some(item);
        let runner_up = others.first().map_or(0, |hit| hit.relevance);
        let lead = first.relevance.saturating_sub(runner_up);
        let supported = self.terms.get(&first.package.pin).is_some_and(|entry| {
            entry.matches_name(query) || entry.supports_query(&terms, brief, lead)
        });
        if !exact && (!supported || first.relevance <= 1 || lead == 0) {
            return Err(self.suggestions(first, others, &terms));
        }
        Ok(item)
    }

    fn suggestions(
        &self,
        first: &SearchResult<'_>,
        others: &[SearchResult<'_>],
        terms: &BTreeSet<&str>,
    ) -> String {
        let mut compatible = others.iter().filter(|hit| {
            hit.compatibility == Compatibility::Compatible && hit.open_slots.is_empty()
        });
        let helper = self.terms.get(&first.package.pin);
        let combined = compatible.clone().find(|hit| {
            hit.requires(&first.package.pin, &first.variant.name)
                && self
                    .terms
                    .get(&hit.package.pin)
                    .zip(helper)
                    .is_some_and(|(parent, helper)| parent.names_extra_work(helper, terms))
        });
        let (primary, alternative) = if let Some(parent) = combined {
            (parent, Some(first))
        } else {
            (
                first,
                compatible.find(|hit| hit.relevance == first.relevance),
            )
        };
        let mut advice =
            String::from("Use an ID only if it fits. Retry with just the ID or rephrase.");
        for hit in std::iter::once(primary).chain(alternative) {
            advice.push('\n');
            advice.push_str(&hit.package.pin.id);
            advice.push_str(" · ");
            advice.push_str(&hit.package.purpose);
        }
        advice
    }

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
        parents.limit = usize::MAX;
        let mut matches = self.search(&parents).results;
        // Prefer direct users and reusable architectures in the small advisory list.
        matches.sort_by_key(|hit| {
            let direct = hit.variant.required_children.iter().any(|child| {
                child.pin == selected.package.pin && child.variant == selected.variant.name
            });
            (!direct, hit.package.kind != PackageKind::Shape)
        });
        matches.truncate(4);
        matches
    }

    /// Prefer the unique smallest graph containing all first choices.
    /// Otherwise identify a single parent whose direct inputs were all requested.
    /// Internal dependencies need not be exposed by the public interface.
    pub(crate) fn shared_module(
        &self,
        tasks: &[(SearchRequest, SearchReport<'_>)],
    ) -> Option<(&'static Item, Vec<usize>)> {
        if tasks.len() < 2 {
            return None;
        }
        let mut combined = SearchRequest::new("");
        combined.modules_only = true;
        for (_, report) in tasks {
            let hit = report.results.first()?;
            if hit.compatibility != Compatibility::Compatible || !hit.open_slots.is_empty() {
                return None;
            }
            combined
                .includes
                .insert((hit.package.pin.clone(), hit.variant.name.clone()));
        }
        if combined.includes.len() < 2 {
            return None;
        }

        let allowed = |hit: &SearchResult<'_>| {
            tasks.iter().all(|(request, _)| {
                request.accepts_package(hit.package)
                    && request.accepts_variant(&hit.package.pin, hit.variant)
            })
        };
        // An exact hit can already contain the other selections.
        for (_, report) in tasks {
            let hit = report.results.first()?;
            if allowed(hit)
                && combined.includes.iter().all(|(pin, variant)| {
                    (hit.package.pin == *pin && hit.variant.name == *variant)
                        || hit.requires(pin, variant)
                })
            {
                return Some((
                    Item::lookup(&hit.package.pin.to_string())?,
                    (1..=tasks.len()).collect(),
                ));
            }
        }

        combined.limit = usize::MAX;
        let report = self.search(&combined);
        let mut candidates = report.results.iter().filter(|hit| allowed(hit));
        let Some(nearest) = candidates.next() else {
            return self.subset_module(tasks, &combined);
        };
        if candidates
            .next()
            .is_some_and(|other| other.required_children.len() == nearest.required_children.len())
        {
            return None;
        }
        Some((
            Item::lookup(&nearest.package.pin.to_string())?,
            (1..=tasks.len()).collect(),
        ))
    }

    fn subset_module(
        &self,
        tasks: &[(SearchRequest, SearchReport<'_>)],
        combined: &SearchRequest,
    ) -> Option<(&'static Item, Vec<usize>)> {
        if combined.includes.len() < 3 {
            return None;
        }
        let selected = combined
            .includes
            .iter()
            .map(|(pin, variant)| (pin, variant))
            .collect::<BTreeSet<_>>();
        let mut candidates = self.packages.values().filter_map(|package| {
            let [variant] = package.variants.as_slice() else {
                return None;
            };
            if variant.required_children.len() < 2
                || selected.contains(&(&package.pin, &variant.name))
            {
                return None;
            }
            let inputs = variant
                .required_children
                .iter()
                .map(|child| (&child.pin, &child.variant))
                .collect::<BTreeSet<_>>();
            if inputs.len() < 2 || !inputs.is_subset(&selected) {
                return None;
            }
            let item = Item::lookup(&package.pin.to_string())?;
            if package != &item.package() {
                return None;
            }
            let mut positions = Vec::new();
            for (position, (request, report)) in (1..).zip(tasks) {
                let hit = report.results.first()?;
                if inputs.contains(&(&hit.package.pin, &hit.variant.name)) {
                    if !request.accepts_package(package)
                        || !request.accepts_variant(&package.pin, variant)
                    {
                        return None;
                    }
                    positions.push(position);
                }
            }
            self.module_graph(
                std::iter::once(package.pin.clone())
                    .chain(selected.iter().map(|(pin, _)| (*pin).clone())),
            )?;
            Some((item, positions))
        });
        let choice = candidates.next()?;
        candidates.next().is_none().then_some(choice)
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
        // Only task text can describe extra work. A version or type name cannot.
        let normalized = index::normalize(&request.query);
        let Lookup::Text(_, mut remaining) = Lookup::new(self, request, &normalized) else {
            return Vec::new();
        };
        let covered = std::iter::once(&selected.package.pin)
            .chain(
                selected
                    .required_children
                    .iter()
                    .map(|part| &part.child.pin),
            )
            .collect::<BTreeSet<_>>();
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

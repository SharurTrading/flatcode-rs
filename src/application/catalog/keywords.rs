//! Advisory matches for descriptions. Resolution and installation use the original ranking.
use std::collections::BTreeMap;

use super::{
    Attribute, Catalog, Constraint, Package, PackagePin, SearchReport, SearchRequest,
    index::normalize, lookup::Lookup,
};

#[derive(Debug)]
pub(super) struct Keywords {
    words: TermIndex,
    fragments: TermIndex,
}

#[derive(Debug)]
struct TermIndex {
    // Document numbers follow the catalog's sorted pin order for this snapshot.
    postings: BTreeMap<String, Vec<(usize, f64)>>,
    lengths: Vec<f64>,
}

type Counts<'a> = BTreeMap<&'a str, f64>;

fn words(text: &str) -> Counts<'_> {
    let mut counts = Counts::new();
    for word in text
        .split_whitespace()
        .filter(|word| word.len() > 1 && !STOP_WORDS.contains(word))
    {
        *counts.entry(word).or_default() += 1.0;
    }
    counts
}

// Strings are normalized and space-padded. Include the boundary spaces to
// distinguish suffixes and prefixes without assuming an English stemmer.
fn fragments(text: &str) -> Counts<'_> {
    let mut counts = Counts::new();
    for (start, _) in text.char_indices() {
        let suffix = &text[start..];
        if suffix.chars().nth(1) == Some(' ') {
            continue;
        }
        for (end, ch) in suffix.char_indices().take(5).skip(2) {
            *counts
                .entry(&suffix[..end.saturating_add(ch.len_utf8())])
                .or_default() += 1.0;
            if ch == ' ' {
                break;
            }
        }
    }
    counts
}

const STOP_WORDS: &[&str] = &[
    "the", "for", "by", "and", "with", "or", "to", "is", "it", "its", "in", "as", "at", "of", "on",
    "an", "this", "that", "when", "from", "we", "be", "only", "do", "me", "my", "need", "want",
    "should", "each", "after", "before", "where", "how", "can", "our", "get", "any", "have",
    "more", "all", "which", "but", "so",
];

fn description(package: &Package) -> String {
    // Give the stated purpose extra weight relative to incidental assumptions.
    let mut parts = vec![
        package.pin.id.as_str(),
        &package.name,
        &package.purpose,
        &package.purpose,
    ];
    for fact in package.variants.iter().flat_map(|v| &v.facts) {
        if let Constraint::Attribute {
            attribute: Attribute::Assumption,
            value,
        } = fact
        {
            parts.push(value);
        }
    }
    format!(" {} ", normalize(&parts.join(" ")))
}

fn rarity(documents: usize, matches: usize) -> f64 {
    let count = |n| f64::from(u32::try_from(n).unwrap_or(u32::MAX)) + 1.0;
    1.0 + (count(documents) / count(matches)).ln()
}

impl Keywords {
    fn build(packages: &BTreeMap<PackagePin, Package>) -> Self {
        let docs: Vec<_> = packages.values().map(description).collect();
        Self {
            words: TermIndex::build(&docs, words),
            fragments: TermIndex::build(&docs, fragments),
        }
    }

    fn scores(&self, normalized: &str) -> Vec<f64> {
        let text = format!(" {normalized} ");
        let mut scores = self.words.scores(words(&text));
        for (score, partial) in scores
            .iter_mut()
            .zip(self.fragments.scores(fragments(&text)))
        {
            *score += partial;
        }
        scores
    }
}

impl TermIndex {
    fn build(docs: &[String], count_terms: fn(&str) -> Counts<'_>) -> Self {
        let mut postings: BTreeMap<String, Vec<(usize, f64)>> = BTreeMap::new();
        for (doc, text) in docs.iter().enumerate() {
            for (term, count) in count_terms(text) {
                postings
                    .entry(term.to_owned())
                    .or_default()
                    .push((doc, 1.0 + count.ln()));
            }
        }
        let mut lengths = vec![0.0; docs.len()];
        // Sum in term order so equal scores stay equal across processes.
        for list in postings.values_mut() {
            let idf = rarity(docs.len(), list.len());
            for (doc, weight) in list {
                *weight *= idf;
                lengths[*doc] += *weight * *weight;
            }
        }
        for length in &mut lengths {
            *length = length.sqrt().max(1.0);
        }
        Self { postings, lengths }
    }

    fn scores(&self, counts: Counts<'_>) -> Vec<f64> {
        let mut scores = vec![0.0; self.lengths.len()];
        let mut squared = 0.0;
        for (word, count) in counts {
            if let Some(list) = self.postings.get(word) {
                let query_weight = (1.0 + count.ln()) * rarity(scores.len(), list.len());
                squared += query_weight * query_weight;
                for &(doc, weight) in list {
                    scores[doc] += query_weight * weight / self.lengths[doc];
                }
            }
        }
        let norm = squared.sqrt().max(1.0);
        for score in &mut scores {
            *score /= norm;
        }
        scores
    }
}

impl Catalog {
    /// Keep the first three matches in order and offer up to three more from
    /// the description index. These suggestions cannot authorize an export.
    #[must_use]
    pub fn shortlist(&self, request: &SearchRequest) -> SearchReport<'_> {
        let normalized = normalize(&request.query);
        let lookup = Lookup::new(self, request, &normalized);
        if !request.modules_only
            || request.target().is_some()
            || !request.requirements().is_empty()
            || !matches!(lookup, Lookup::Text(_,ref words) if words.len() >= 4)
        {
            return self.search(request);
        }
        let mut all = request.clone();
        all.offset = 0;
        all.limit = usize::MAX;
        let mut report = self.search(&all);
        if !report.results.is_empty() {
            self.supplement(request, &normalized, &mut report.results);
        }
        report.total_matches = report.results.len();
        report.results = report
            .results
            .into_iter()
            .skip(request.offset)
            .take(request.limit)
            .collect();
        report
    }

    fn supplement<'a>(
        &'a self,
        request: &SearchRequest,
        normalized: &str,
        results: &mut Vec<super::SearchResult<'a>>,
    ) {
        let scores = self
            .keywords
            .get_or_init(|| Keywords::build(&self.packages))
            .scores(normalized);
        let mut ranked: Vec<_> = self
            .packages
            .iter()
            .zip(scores)
            .filter(|((_, package), score)| *score > 0.0 && request.accepts_package(package))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut next = results.len().min(3);
        for ((pin, package), _) in ranked {
            if next >= 6 {
                break;
            }
            let [variant] = package.variants.as_slice() else {
                continue;
            };
            if !request.accepts_variant(pin, variant) {
                continue;
            }
            let position = results.iter().position(|hit| &hit.package.pin == pin);
            if position.is_some_and(|i| i < next) {
                continue;
            }
            let hit = if let Some(i) = position {
                if !results[i].covers(&request.includes) {
                    continue;
                }
                results.remove(i)
            } else {
                let candidate = self.preview(package, variant, 0, request);
                if !candidate.covers(&request.includes) {
                    continue;
                }
                candidate
            };
            results.insert(next, hit);
            next = next.saturating_add(1);
        }
    }
}

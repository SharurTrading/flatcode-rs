//! Rank project names and declarations using words, concepts and name prefixes.

use super::navigation::{Entry, ProjectIndex};
use std::collections::BTreeSet;

const CONCEPTS: &[&[&str]] = &[
    &[
        "eligibility",
        "eligible",
        "qualify",
        "qualified",
        "qualification",
        "ready",
        "readiness",
        "approve",
        "approved",
        "approval",
    ],
    &[
        "validate",
        "validation",
        "validator",
        "verify",
        "verification",
    ],
    &["find", "search", "lookup", "query"],
    &["filter", "select", "selection"],
    &["schedule", "scheduled", "scheduling", "scheduler"],
    &["page", "paging", "paginate", "pagination"],
    &[
        "dedup",
        "deduplicate",
        "deduplication",
        "duplicate",
        "uniqueness",
        "unique",
    ],
    &["dependency", "prerequisite", "requirement", "requires"],
    &["revision", "version"],
    &["consensus", "agreement", "agree", "agreed"],
    &["conflict", "disagreement", "dispute", "disputed"],
    &["price", "pricing", "cost", "costing", "charge"],
    &["persist", "persistence", "storage", "store"],
    &["serialize", "serialization", "encode", "encoding"],
    &["deserialize", "deserialization", "decode", "decoding"],
    &["failure", "error", "failed"],
];

pub(super) fn find<'a>(index: &'a ProjectIndex, query: &str) -> Vec<Entry<'a>> {
    let query = query.trim();
    let query_words = words(query);
    let terms = query_words
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let mut results: Vec<_> = index
        .symbols()
        .chain(index.entries())
        .filter_map(|entry| score(entry, query, &query_words, &terms).map(|score| (score, entry)))
        .collect();
    results.sort_by_key(|&(score, entry)| {
        (
            score,
            entry.symbol.is_some_and(|s| s.test),
            entry.source.managed,
            entry.path,
            entry.symbol.map(|s| s.line),
        )
    });
    results.into_iter().map(|(_, entry)| entry).collect()
}

impl ProjectIndex {
    /// A symptom can mention details that never appear in code. Require two distinct
    /// terms in one declaration. Keep short keyword searches strict.
    pub(crate) fn symptom_matches(&self, query: &str) -> Vec<Entry<'_>> {
        const COMMON: &[&str] = &[
            "this", "that", "are", "not", "from", "when", "what", "which", "why", "does", "after",
            "before", "but", "still", "how", "can",
        ];
        let terms: BTreeSet<_> = words(query)
            .into_iter()
            .filter(|word| word.len() >= 3 && !COMMON.contains(&word.as_str()))
            .collect();
        if terms.len() < 4 || !query.contains(char::is_whitespace) {
            return Vec::new();
        }
        let mut ranked = Vec::new();
        for entry in self.symbols() {
            let Some(symbol) = entry.symbol else { continue };
            let Some(body) = entry.source.text.get(symbol.range.clone()) else {
                continue;
            };
            let mut hits = BTreeSet::new();
            for word in words(body) {
                if let Some(term) = terms
                    .iter()
                    .find(|term| word == **term || plural_of(term, &word) || plural_of(&word, term))
                {
                    hits.insert(term);
                }
            }
            if hits.len() >= 2 {
                let rank = (
                    std::cmp::Reverse(hits.len()),
                    symbol.test,
                    entry.source.managed,
                    symbol.range.len(),
                    entry.path,
                    symbol.line,
                );
                ranked.push((rank, entry));
            }
        }
        ranked.sort_by_key(|&(rank, _)| rank);
        ranked.into_iter().map(|(_, entry)| entry).collect()
    }

    /// UI labels, field names and symptoms in a request can span several declarations.
    pub(crate) fn source_matches(&self, query: &str) -> Vec<Entry<'_>> {
        let terms: BTreeSet<_> = words(query).into_iter().collect();
        if terms.is_empty() {
            return Vec::new();
        }
        self.entries()
            .filter(|entry| {
                let mut missing: BTreeSet<_> = terms.iter().map(String::as_str).collect();
                entry.source.text.lines().any(|line| {
                    for word in words(line) {
                        missing.remove(word.as_str());
                    }
                    missing.is_empty()
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    tier: u8,
    weakest: usize,
    cost: usize,
}

fn score(
    entry: Entry<'_>,
    query: &str,
    query_words: &[String],
    terms: &BTreeSet<&str>,
) -> Option<Rank> {
    let name = entry.name();
    let short = if entry.symbol.is_none() {
        entry
            .source
            .binding
            .as_ref()
            .and_then(|b| b.name.rsplit_once('.').map(|(_, short)| short))
    } else {
        None
    };
    let qualified = entry.symbol.map(|s| s.qualified.as_str());
    let identities = [Some(name), qualified];
    if identities.into_iter().flatten().any(|id| id == query)
        || (query.starts_with(entry.path) && entry.location() == query)
    {
        return Some(Rank {
            tier: 0,
            weakest: 0,
            cost: 0,
        });
    }
    let folded = query.to_lowercase();
    if short == Some(query)
        || identities
            .into_iter()
            .flatten()
            .chain(short)
            .any(|id| id.to_lowercase() == folded)
    {
        return Some(Rank {
            tier: 1,
            weakest: 0,
            cost: 0,
        });
    }
    if terms.is_empty() {
        return None;
    }

    let name_words = words(name);
    if name_words == query_words || short.is_some_and(|short| words(short) == query_words) {
        return Some(Rank {
            tier: 2,
            weakest: 0,
            cost: 0,
        });
    }
    let detail_words = entry.symbol.map_or_else(
        || {
            entry
                .source
                .binding
                .as_ref()
                .map_or_else(Vec::new, |binding| words(&binding.detail))
        },
        |symbol| {
            words(&symbol.signature)
                .into_iter()
                .chain(words(&symbol.docs))
                .collect()
        },
    );
    let path_words = words(entry.path);
    let mut weakest = 0;
    let mut cost = 0usize;
    for term in terms {
        let best = [(&name_words, 0usize), (&detail_words, 3), (&path_words, 4)]
            .into_iter()
            .flat_map(|(words, field)| {
                words.iter().filter_map(move |word| {
                    match_cost(term, word)
                        .or_else(|| (field == 0 && prefix(term, word)).then_some(5))
                        .map(|cost| field.saturating_add(cost))
                })
            })
            .min()?;
        weakest = weakest.max(best);
        cost = cost.saturating_add(best);
    }
    Some(Rank {
        tier: 3,
        weakest,
        cost,
    })
}

fn match_cost(left: &str, right: &str) -> Option<usize> {
    if left == right {
        Some(0)
    } else if plural_of(left, right) || plural_of(right, left) {
        Some(1)
    } else if CONCEPTS.iter().any(|group| {
        let includes = |word: &str| {
            group
                .iter()
                .any(|&member| member == word || plural_of(word, member))
        };
        includes(left) && includes(right)
    }) {
        Some(2)
    } else {
        None
    }
}

fn prefix(query: &str, word: &str) -> bool {
    let length = query.chars().count();
    length >= 3 && length.saturating_mul(2) >= word.chars().count() && word.starts_with(query)
}

fn plural_of(plural: &str, singular: &str) -> bool {
    if singular.chars().count() < 3 {
        return false;
    }
    if !singular.ends_with('s')
        && !plural.ends_with("us")
        && !plural.ends_with("is")
        && plural.strip_suffix('s') == Some(singular)
    {
        return true;
    }
    if let Some(singular_stem) = singular.strip_suffix('y') {
        return plural.strip_suffix("ies") == Some(singular_stem);
    }
    plural.strip_suffix("es") == Some(singular)
        && ["ch", "sh", "x", "z", "s"]
            .iter()
            .any(|ending| singular.ends_with(ending))
}

fn words(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut word = String::new();
    let mut previous: Option<char> = None;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        let camel_boundary = ch.is_uppercase()
            && previous.is_some_and(|prev| {
                prev.is_lowercase()
                    || (prev.is_uppercase() && chars.peek().is_some_and(|next| next.is_lowercase()))
            });
        if (!ch.is_alphanumeric() || camel_boundary) && !word.is_empty() {
            result.push(std::mem::take(&mut word));
        }
        if ch.is_alphanumeric() {
            word.extend(ch.to_lowercase());
            previous = Some(ch);
        } else {
            previous = None;
        }
    }
    if !word.is_empty() {
        result.push(word);
    }
    result.retain(|word| {
        !matches!(
            word.as_str(),
            "a" | "an" | "and" | "for" | "the" | "of" | "to" | "with" | "in" | "is"
        )
    });
    result
}

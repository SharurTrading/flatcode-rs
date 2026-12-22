//! Walk recorded design relationships and source name references independently.

use super::navigation::{Entry, ProjectIndex};
use std::collections::{BTreeSet, VecDeque};

pub(crate) const MAX_DEPTH: usize = 6;
pub(crate) const MAX_STEPS: usize = 48;

#[derive(Clone, Copy)]
pub(crate) enum Relation {
    Planned,
    Source,
}

pub(crate) enum Target<'a> {
    Known(Entry<'a>),
    Unresolved { name: &'a str, reason: &'static str },
}

pub(crate) struct Step<'a> {
    pub depth: usize,
    pub from: Entry<'a>,
    pub target: Target<'a>,
    pub visited: bool,
}

pub(crate) struct Trace<'a> {
    pub steps: Vec<Step<'a>>,
    pub truncated: bool,
}

pub(crate) fn walk<'a>(index: &'a ProjectIndex, start: Entry<'a>, relation: Relation) -> Trace<'a> {
    let roots: Vec<_> = match relation {
        Relation::Planned => planned_root(start).into_iter().collect(),
        Relation::Source if start.symbol.is_none() => index
            .symbols()
            .filter(|entry| entry.path == start.path)
            .collect(),
        Relation::Source => vec![start],
    };
    let mut visited = roots
        .iter()
        .map(|&entry| identity(entry))
        .collect::<BTreeSet<_>>();
    let mut pending: VecDeque<_> = roots.into_iter().map(|entry| (0usize, entry)).collect();
    let mut trace = Trace {
        steps: Vec::new(),
        truncated: false,
    };
    while let Some((depth, from)) = pending.pop_front() {
        let targets = match relation {
            Relation::Planned => planned_targets(index, from),
            Relation::Source => index.referenced_symbols(from).map(Target::Known).collect(),
        };
        if depth == MAX_DEPTH {
            trace.truncated |= !targets.is_empty();
            continue;
        }
        for target in targets {
            if trace.steps.len() == MAX_STEPS {
                trace.truncated = true;
                return trace;
            }
            let distance = depth.saturating_add(1);
            let mut already_visited = false;
            if let Target::Known(entry) = target {
                already_visited = !visited.insert(identity(entry));
                if !already_visited {
                    pending.push_back((distance, entry));
                }
            }
            trace.steps.push(Step {
                depth: distance,
                from,
                target,
                visited: already_visited,
            });
        }
    }
    trace
}

fn identity(entry: Entry<'_>) -> (&str, Option<usize>) {
    (entry.path, entry.symbol.map(|symbol| symbol.range.start))
}

fn planned_root(start: Entry<'_>) -> Option<Entry<'_>> {
    let binding = start.source.binding.as_ref()?;
    let matches = start.symbol.is_none_or(|symbol| {
        binding
            .name
            .rsplit_once('.')
            .is_some_and(|(_, short)| short == symbol.name)
    });
    matches.then_some(Entry {
        symbol: None,
        ..start
    })
}

fn planned_targets<'a>(index: &'a ProjectIndex, from: Entry<'a>) -> Vec<Target<'a>> {
    let Some(binding) = &from.source.binding else {
        return Vec::new();
    };
    binding
        .uses
        .iter()
        .map(|name| {
            let mut matches = index.entries().filter(|entry| {
                entry
                    .source
                    .binding
                    .as_ref()
                    .is_some_and(|b| b.name == *name)
            });
            match (matches.next(), matches.next()) {
                (Some(entry), None) => Target::Known(entry),
                (None, _) => Target::Unresolved {
                    name,
                    reason: "missing binding",
                },
                (Some(_), Some(_)) => Target::Unresolved {
                    name,
                    reason: "ambiguous binding",
                },
            }
        })
        .collect()
}

//! Combine the last applied design with observations from the current working tree.

use std::collections::{BTreeMap, BTreeSet};

/// Read-only access to the current project. No generation or validation is requested.
pub trait ProjectReader {
    /// Return no index outside a generated project.
    ///
    /// # Errors
    /// Report unreadable state or a source tree that cannot be inspected safely.
    fn read_project(&self) -> Result<Option<ProjectIndex>, String>;
}

pub(crate) fn select_binding<'a>(
    command: &str,
    entries: impl Iterator<Item = (&'a str, &'a str)>,
    name: Option<&str>,
) -> Result<String, String> {
    let Some(name) = name else {
        let mut names: Vec<_> = entries.map(|(id, _)| id).collect();
        names.sort_unstable();
        return Ok(names.join("\n"));
    };
    let mut matches = entries.filter(|(key, _)| {
        *key == name || key.rsplit_once('.').is_some_and(|(_, short)| short == name)
    });
    let Some((first, detail)) = matches.next() else {
        return Err(format!(
            "unknown name {name:?}, list names with flatcode {command}"
        ));
    };
    if let Some((second, _)) = matches.next() {
        return Err(format!("ambiguous name {name:?}, use {first} or {second}"));
    }
    Ok(detail.to_owned())
}

/// A fresh view for one request. References are candidates, never evidence of execution.
#[derive(Default)]
pub struct ProjectIndex {
    pub(crate) project: String,
    pub(crate) files: BTreeMap<String, Source>,
    pub(crate) issues: BTreeSet<String>,
}

#[derive(Default)]
pub(crate) struct Source {
    pub managed: bool,
    pub binding: Option<Binding>,
    pub symbols: Vec<Symbol>,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    pub name: String,
    pub detail: String,
    pub uses: Vec<String>,
    pub starter: Option<String>,
}

pub(crate) struct Symbol {
    pub name: String,
    pub qualified: String,
    pub signature: String,
    pub line: usize,
    pub test: bool,
    pub references: BTreeSet<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct Entry<'a> {
    pub path: &'a str,
    pub source: &'a Source,
    pub symbol: Option<&'a Symbol>,
}

impl<'a> Entry<'a> {
    pub fn name(self) -> &'a str {
        if let Some(symbol) = self.symbol {
            &symbol.name
        } else if let Some(binding) = &self.source.binding {
            &binding.name
        } else {
            self.path
        }
    }

    pub fn location(self) -> String {
        self.symbol.map_or_else(
            || self.path.to_owned(),
            |s| format!("{}:{}", self.path, s.line),
        )
    }

    pub fn kind(self) -> &'static str {
        if self.symbol.is_some_and(|s| s.test) {
            "test"
        } else if self.source.managed {
            "generated"
        } else {
            "local"
        }
    }

    fn selected(self) -> impl Iterator<Item = &'a Symbol> {
        self.source
            .symbols
            .iter()
            .filter(move |s| self.symbol.is_none_or(|one| std::ptr::eq(*s, one)))
    }

    fn names(self) -> impl Iterator<Item = &'a str> {
        self.selected()
            .flat_map(|s| [s.name.as_str(), s.qualified.as_str()])
    }
}

impl ProjectIndex {
    pub(crate) fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.files.iter().map(|(path, source)| Entry {
            path,
            source,
            symbol: None,
        })
    }

    fn symbols(&self) -> impl Iterator<Item = Entry<'_>> {
        self.entries().flat_map(|file| {
            file.source.symbols.iter().map(move |s| Entry {
                symbol: Some(s),
                ..file
            })
        })
    }

    pub(crate) fn has_source_selector(&self, name: &str) -> bool {
        name.contains('/') || self.symbols().any(|entry| entry.name() == name)
    }

    pub(crate) fn resolve(&self, name: &str) -> Result<Entry<'_>, String> {
        if let Some(file) = self.entries().find(|e| e.path == name || e.name() == name) {
            return Ok(file);
        }
        let mut matches = Vec::new();
        for file in self.entries() {
            let binding = file.source.binding.as_ref().is_some_and(|b| {
                b.name
                    .rsplit_once('.')
                    .is_some_and(|(_, short)| short == name)
            });
            let before = matches.len();
            for s in &file.source.symbols {
                if s.name == name
                    || (name.starts_with(file.path) && name == format!("{}:{}", file.path, s.line))
                {
                    matches.push(Entry {
                        symbol: Some(s),
                        ..file
                    });
                }
            }
            if binding && matches.len() == before {
                matches.push(file);
            }
        }
        match matches.as_slice() {
            [] => Err(format!("unknown name {name:?}, try flatcode find {name:?}")),
            [entry] => Ok(*entry),
            _ => Err(format!(
                "ambiguous {name:?}, select a location: {}",
                matches
                    .iter()
                    .map(|e| e.location())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }

    pub(crate) fn find(&self, query: &str) -> Vec<Entry<'_>> {
        let query = query.to_lowercase();
        let words: Vec<_> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut results = Vec::new();
        for entry in self.symbols().chain(self.entries()) {
            let name = entry.name().to_lowercase();
            let detail = entry.symbol.map_or_else(
                || entry.source.binding.as_ref().map_or("", |b| &b.detail),
                |s| s.signature.as_str(),
            );
            let contains = |text: &str| words.iter().all(|w| text.contains(w));
            let score = if name == query {
                0
            } else if contains(&name) {
                1
            } else if contains(&format!("{} {} {}", entry.path, name, detail).to_lowercase()) {
                2
            } else {
                continue;
            };
            results.push((score, entry.source.managed, entry.path, entry));
        }
        results.sort_by_key(|&(score, managed, path, _)| (score, managed, path));
        results.into_iter().map(|(_, _, _, e)| e).collect()
    }

    pub(crate) fn dependencies<'a>(&'a self, start: Entry<'a>) -> Vec<Entry<'a>> {
        let refs: BTreeSet<_> = start
            .selected()
            .flat_map(|s| s.references.iter().map(String::as_str))
            .collect();
        self.symbols()
            .filter(|entry| {
                (entry.path != start.path
                    || start
                        .symbol
                        .is_some_and(|s| entry.symbol.is_some_and(|other| !std::ptr::eq(s, other))))
                    && entry.names().any(|key| refs.contains(key))
            })
            .collect()
    }

    /// Work backwards through name references. A cycle must not expand a symbol twice.
    pub(crate) fn affected<'a>(
        &'a self,
        start: Entry<'a>,
        recursive: bool,
    ) -> Vec<(usize, Entry<'a>)> {
        let mut references: BTreeMap<&str, Vec<Entry<'_>>> = BTreeMap::new();
        for entry in self.symbols() {
            if let Some(s) = entry.symbol {
                for name in &s.references {
                    references.entry(name).or_default().push(entry);
                }
            }
        }
        let mut pending: std::collections::VecDeque<_> =
            start.names().map(|n| (0usize, n)).collect();
        let mut expanded = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut result = Vec::new();
        while let Some((depth, name)) = pending.pop_front() {
            if !expanded.insert(name) {
                continue;
            }
            for &entry in references.get(name).into_iter().flatten() {
                if start
                    .symbol
                    .zip(entry.symbol)
                    .is_some_and(|(root, caller)| std::ptr::eq(root, caller))
                {
                    continue;
                }
                if !seen.insert((entry.path, entry.symbol.map(|s| s.line), entry.name())) {
                    continue;
                }
                let distance = depth.saturating_add(1);
                result.push((distance, entry));
                if recursive && !entry.symbol.is_some_and(|s| s.test) {
                    pending.extend(entry.names().map(|name| (distance, name)));
                }
            }
        }
        result
    }
}

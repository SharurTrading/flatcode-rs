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

/// Inspect a named function or replace its body against a reviewed version.
pub trait ProjectEditor {
    /// Return both edit versions and focused context for a rule and its tests.
    ///
    /// # Errors
    /// Reject ambiguous, unreadable or protected targets.
    fn inspect_change(&self, name: &str, tests: &str) -> Result<String, String>;

    /// Inspect application tests, append cases or replace one named case's body.
    ///
    /// # Errors
    /// Reject stale, invalid, ambiguous or protected edits.
    fn edit_tests(
        &self,
        path: &str,
        name: Option<&str>,
        replacement: Option<(&str, &str)>,
    ) -> Result<String, String>;

    /// Without a replacement, return the version and declaration.
    ///
    /// # Errors
    /// Reject ambiguous, protected, invalid or stale edits.
    fn edit_function(
        &self,
        name: &str,
        replacement: Option<(&str, &str)>,
    ) -> Result<String, String>;
}

impl ProjectIndex {
    pub(crate) fn application_source(&self, path: &str) -> Result<&str, String> {
        self.files
            .get(path)
            .filter(|source| path.starts_with("src/") && source.readable && !source.managed)
            .map(|source| source.text.as_str())
            .ok_or_else(|| format!("expected an application source under src: {path}"))
    }

    pub(crate) fn editable(&self, name: &str) -> Result<Entry<'_>, String> {
        let entry = self.resolve(name)?;
        let symbol = entry.symbol.ok_or("select a named function")?;
        if entry.source.managed || !entry.path.starts_with("src/") || symbol.test {
            return Err("only application functions under src can be edited".into());
        }
        if name != symbol.name && name != symbol.qualified && !entry.at(name) {
            return Err("edit by function name or qualified name".into());
        }
        Ok(entry)
    }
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
    pub(crate) patterns: Vec<AppliedPattern>,
    pub(crate) files: BTreeMap<String, Source>,
    pub(crate) issues: BTreeSet<String>,
    pub(crate) changes: BTreeMap<String, String>,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppliedPattern {
    pub pin: String,
    pub module: String,
    pub path: String,
    pub declarations: Vec<String>,
    pub requires: Vec<String>,
    pub component: bool,
    // A selection can be indirect, with no direct call in the generated consumer.
    pub consumers: BTreeMap<String, Option<Vec<String>>>,
    pub via: Option<String>,
}

#[derive(Default)]
pub(crate) struct Source {
    pub managed: bool,
    pub binding: Option<Binding>,
    pub symbols: Vec<Symbol>,
    pub text: String,
    pub readable: bool,
    pub proof_spec: Option<String>,
}

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    pub name: String,
    pub detail: String,
    pub uses: Vec<String>,
    pub starter: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Symbol {
    pub name: String,
    pub qualified: String,
    pub signature: String,
    pub line: usize,
    pub end_line: usize,
    pub range: std::ops::Range<usize>,
    pub docs: String,
    pub test: bool,
    pub references: BTreeMap<String, Option<usize>>,
    pub calls: Vec<Call>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Call {
    pub target: Vec<String>,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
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

    /// Match a full module path such as `stays::booking::book`.
    pub(crate) fn at(self, name: &str) -> bool {
        let file = self
            .path
            .strip_prefix("src/")
            .and_then(|path| path.strip_suffix(".rs"));
        self.symbol
            .zip(name.rsplit_once("::"))
            .is_some_and(|(symbol, (module, function))| {
                symbol.name == function && file == Some(module.replace("::", "/").as_str())
            })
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

    pub(crate) fn reference_line(self, target: Self) -> Option<usize> {
        let references = &self.symbol?.references;
        target
            .names()
            .filter_map(|name| references.get(name).copied().flatten())
            .min()
    }
}

impl ProjectIndex {
    pub(crate) fn pattern(&self, query: &str) -> Result<Option<&AppliedPattern>, String> {
        let mut matches = self.patterns.iter().filter(|pattern| {
            pattern.pin == query
                || pattern
                    .pin
                    .split_once('@')
                    .is_some_and(|(id, _)| id == query)
                || query.strip_prefix("pattern.") == Some(pattern.module.as_str())
        });
        let found = matches.next();
        if matches.next().is_some() {
            return Err(format!("ambiguous applied pattern {query:?}"));
        }
        if found.is_none() && query.contains('@') && !query.contains(char::is_whitespace) {
            if self.patterns.is_empty() {
                return Err("pattern pins unavailable in this applied manifest".into());
            }
            return Err(format!("no applied pattern pin {query:?}"));
        }
        Ok(found)
    }

    pub(crate) fn current_generated(&self, path: &str) -> Option<&Source> {
        self.files
            .get(path)
            .filter(|source| source.managed && source.readable && !self.changes.contains_key(path))
    }

    pub(crate) fn generated_calls<'a>(
        &'a self,
        pattern: &AppliedPattern,
        path: &str,
        target: &'a [String],
    ) -> impl Iterator<Item = (&'a Symbol, &'a Call)> {
        self.current_generated(&pattern.path)
            .filter(|_| {
                pattern
                    .via
                    .as_deref()
                    .is_none_or(|via| self.current_generated(via).is_some())
            })
            .and_then(|_| self.current_generated(path))
            .into_iter()
            .flat_map(|source| &source.symbols)
            .filter(|symbol| !symbol.test)
            .flat_map(move |symbol| {
                symbol
                    .calls
                    .iter()
                    .filter(move |call| call.target == target)
                    .map(move |call| (symbol, call))
            })
    }

    pub(crate) fn candidate_calls<'a>(
        &'a self,
        pattern: &'a AppliedPattern,
    ) -> impl Iterator<Item = (Entry<'a>, &'a Call)> {
        let dependents: BTreeSet<_> = self
            .patterns
            .iter()
            .filter(|parent| parent.requires.contains(&pattern.pin))
            .map(|parent| parent.path.as_str())
            .collect();
        self.symbols()
            .filter(move |caller| {
                !caller.source.managed
                    || caller.kind() == "test"
                    || dependents.contains(caller.path)
            })
            .flat_map(move |caller| {
                caller
                    .symbol
                    .into_iter()
                    .flat_map(|symbol| &symbol.calls)
                    .filter_map(move |call| {
                        // Match a named function or the owner of an associated function.
                        call.target
                            .iter()
                            .rev()
                            .take(2)
                            .any(|name| pattern.declarations.contains(name))
                            .then_some((caller, call))
                    })
            })
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.files.iter().map(|(path, source)| Entry {
            path,
            source,
            symbol: None,
        })
    }

    pub(crate) fn symbols(&self) -> impl Iterator<Item = Entry<'_>> {
        self.entries().flat_map(|file| {
            file.source.symbols.iter().map(move |s| Entry {
                symbol: Some(s),
                ..file
            })
        })
    }

    pub(crate) fn resolve(&self, name: &str) -> Result<Entry<'_>, String> {
        if let Some(file) = self.entries().find(|e| e.path == name) {
            return Ok(file);
        }
        let exact: Vec<_> = self
            .entries()
            .filter(|e| e.name() == name)
            .chain(self.symbols().filter(|e| {
                e.symbol.is_some_and(|s| s.qualified == name)
                    || e.at(name)
                    || (name.starts_with(e.path) && e.location() == name)
            }))
            .collect();
        if !exact.is_empty() {
            return select_entry(name, &exact);
        }
        if let Some((path, line)) = name.rsplit_once(':')
            && let Ok(line) = line.parse::<usize>()
            && let Some((path, entry)) = self.files.get_key_value(path)
        {
            let containing = entry
                .symbols
                .iter()
                .filter(|s| (s.line..=s.end_line).contains(&line));
            if let Some(length) = containing.clone().map(|s| s.range.len()).min() {
                let matches: Vec<_> = containing
                    .filter(|s| s.range.len() == length)
                    .map(|s| Entry {
                        path,
                        source: entry,
                        symbol: Some(s),
                    })
                    .collect();
                return select_entry(name, &matches);
            }
        }
        let mut matches = Vec::new();
        for file in self.entries() {
            let binding = file.source.binding.as_ref().is_some_and(|b| {
                b.name
                    .rsplit_once('.')
                    .is_some_and(|(_, short)| short == name)
            });
            let before = matches.len();
            matches.extend(
                file.source
                    .symbols
                    .iter()
                    .filter(|s| s.name == name)
                    .map(|s| Entry {
                        symbol: Some(s),
                        ..file
                    }),
            );
            if binding && matches.len() == before {
                matches.push(file);
            }
        }
        select_entry(name, &matches)
    }

    pub(crate) fn find(&self, query: &str) -> Vec<Entry<'_>> {
        super::project_search::find(self, query)
    }

    pub(crate) fn referenced_symbols<'a>(
        &'a self,
        start: Entry<'a>,
    ) -> impl Iterator<Item = Entry<'a>> + 'a {
        let refs: BTreeSet<_> = start
            .selected()
            .flat_map(|s| s.references.keys().map(String::as_str))
            .collect();
        self.symbols().filter(move |entry| {
            (start.symbol.is_some() || entry.path != start.path)
                && entry.names().any(|key| refs.contains(key))
        })
    }

    pub(crate) fn dependencies<'a>(&'a self, start: Entry<'a>) -> Vec<Entry<'a>> {
        self.referenced_symbols(start)
            .filter(|entry| {
                !start
                    .symbol
                    .zip(entry.symbol)
                    .is_some_and(|(root, target)| std::ptr::eq(root, target))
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
                for name in s.references.keys() {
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

fn select_entry<'a>(name: &str, matches: &[Entry<'a>]) -> Result<Entry<'a>, String> {
    match matches {
        [] => Err(format!("unknown name {name:?}, try flatcode find {name:?}")),
        [entry] => Ok(*entry),
        _ => Err(format!(
            "ambiguous {name:?}, select a location: {}",
            matches
                .iter()
                .map(|entry| format!("{} ({})", entry.location(), entry.name()))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

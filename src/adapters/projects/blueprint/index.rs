//! Keep design notes with the existing generation manifest. Never use notes to choose files to read.
use super::{disk, handoff, render, symbol_cache::SymbolCache, symbols, sync};
use crate::{
    adapters::projects::{LocalProjects, library, snapshot::invalid},
    application::{
        blueprint::{QUEUE, ResolvedBlueprint, pattern_id},
        catalog::Item,
        navigation::{AppliedPattern, Binding, ProjectIndex, ProjectReader},
    },
    domain::blueprint::Pattern,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

#[derive(Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Outline {
    project: String,
    files: BTreeMap<String, Binding>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    patterns: Vec<AppliedPattern>,
}

fn patterns(resolved: &ResolvedBlueprint) -> io::Result<Vec<AppliedPattern>> {
    let plan = resolved.design();
    let components = plan
        .components
        .iter()
        .map(|id| {
            Item::lookup(id)
                .map(|item| item.pin)
                .ok_or_else(|| invalid("unknown applied component"))
        })
        .collect::<io::Result<BTreeSet<_>>>()?;
    let mut patterns = BTreeMap::new();
    for pin in resolved.library().pins() {
        let item = Item::lookup(pin).ok_or_else(|| invalid("unknown resolved pattern"))?;
        let module = library::module(pin)?;
        let names = |values: &[&str]| values.iter().map(|&s| s.to_owned()).collect();
        patterns.insert(
            item.id(),
            AppliedPattern {
                pin: pin.to_owned(),
                module: module.to_owned(),
                path: format!("src/patterns/{module}.rs"),
                declarations: names(item.declarations()),
                requires: names(item.requires()),
                component: components.contains(pin),
                consumers: BTreeMap::new(),
                via: None,
            },
        );
    }
    for (name, service) in &plan.services {
        let pattern = patterns
            .get_mut(pattern_id(service.pattern))
            .ok_or_else(|| invalid("missing service pattern"))?;
        // Match the emitted path, including the search re-export. Changes uses the history service.
        let target = match service.pattern {
            Pattern::Lookup | Pattern::History => Some(vec![pattern.module.clone()]),
            Pattern::Latest | Pattern::Consensus | Pattern::Schedule => {
                let module = &pattern.module;
                Some(vec![module.clone(), module.clone()])
            }
            Pattern::Search => {
                pattern.via = Some("src/search.rs".into());
                Some(
                    ["crate", "search", "SearchResults", "new"]
                        .map(str::to_owned)
                        .into(),
                )
            }
            Pattern::Changes => None,
        };
        pattern
            .consumers
            .insert(format!("src/services/{name}.rs"), target);
    }
    for name in plan.factories.keys() {
        let pattern = patterns
            .get_mut(QUEUE)
            .ok_or_else(|| invalid("missing factory pattern"))?;
        pattern.consumers.insert(
            format!("src/factories/{name}.rs"),
            Some(vec!["BoundedQueue".into(), "new".into()]),
        );
    }
    Ok(patterns.into_values().collect())
}

pub(super) fn outline(resolved: &ResolvedBlueprint, seeds: &render::Files) -> io::Result<Outline> {
    let plan = resolved.design();
    let mut files = BTreeMap::new();
    for (name, detail) in handoff::calls(resolved)?
        .into_iter()
        .chain(handoff::assignments(plan)?)
    {
        let (kind, id) = name
            .split_once('.')
            .ok_or_else(|| invalid("missing binding category"))?;
        let mut uses = Vec::new();
        let path = match kind {
            "record" => format!("src/domain/{}.rs", render::record_module(id)),
            "module" => {
                if let Some(rule) = plan.modules.get(id) {
                    uses.push(format!("record.{}", rule.input));
                    uses.extend(rule.uses.iter().cloned());
                }
                if plan.commands.contains_key(id)
                    || plan.queries.contains_key(id)
                    || plan.helpers.contains_key(id)
                {
                    format!("src/{}.rs", super::placement::module(plan, id))
                } else {
                    format!("src/{id}.rs")
                }
            }
            "policy" => {
                uses.extend(
                    plan.services
                        .values()
                        .filter(|service| service.policy.as_deref() == Some(id))
                        .map(|service| format!("record.{}", service.record)),
                );
                uses.sort_unstable();
                uses.dedup();
                format!("src/policies/{id}.rs")
            }
            "workflow" => {
                uses.extend(
                    plan.workflows[id]
                        .outputs
                        .iter()
                        .map(|n| format!("service.{n}")),
                );
                let mut reviews = BTreeSet::new();
                for (module, total) in plan.scheduled_totals() {
                    if total.schedule.workflow == id {
                        uses.push(format!("module.{module}"));
                        if total.consensus.workflow != id {
                            reviews.insert(&total.consensus.workflow);
                        }
                    }
                }
                uses.extend(reviews.into_iter().map(|name| format!("workflow.{name}")));
                format!("src/workflows/{id}.rs")
            }
            "service" => {
                let service = &plan.services[id];
                uses.push(format!("record.{}", service.record));
                if let Some(source) = &service.from {
                    uses.push(format!("service.{source}"));
                }
                if let Some(policy) = &service.policy {
                    uses.push(format!("policy.{policy}"));
                }
                format!("src/services/{id}.rs")
            }
            "factory" => {
                uses.push(format!("record.{}", plan.factories[id].record));
                format!("src/factories/{id}.rs")
            }
            "pattern" => format!("src/patterns/{id}.rs"),
            _ => return Err(invalid("unknown binding category")),
        };
        let starter = seeds.get(&path).map(|bytes| sync::digest(bytes));
        files.insert(
            path,
            Binding {
                name,
                detail,
                uses,
                starter,
            },
        );
    }
    Ok(Outline {
        project: plan.project.clone(),
        files,
        patterns: patterns(resolved)?,
    })
}

impl ProjectReader for LocalProjects {
    fn read_project(&self) -> Result<Option<ProjectIndex>, String> {
        read(&std::env::current_dir().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
}

fn rust_source(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
}

pub(super) fn read(root: &Path) -> io::Result<Option<ProjectIndex>> {
    let Some((mut hashes, outline)) = sync::inventory(root)? else {
        return Ok(None);
    };
    let mut index = ProjectIndex {
        project: outline.project,
        patterns: outline.patterns,
        ..ProjectIndex::default()
    };
    for (path, binding) in outline.files {
        sync::validate_name(&path)?;
        index.files.entry(path).or_default().binding = Some(binding);
    }
    for path in hashes.keys() {
        if let Some(module) = path
            .strip_prefix("proofs/")
            .and_then(|name| name.strip_suffix(".verus"))
        {
            let source = format!("src/patterns/{module}.rs");
            if hashes.contains_key(&source) {
                index.files.entry(source).or_default().proof_spec = Some(path.clone());
            }
        }
    }
    let paths = source_paths(root, &hashes, &mut index)?;
    inspect_paths(root, paths, &mut hashes, &mut index)?;
    symbols::link(&mut index);
    Ok(Some(index))
}

fn source_paths(
    root: &Path,
    hashes: &BTreeMap<String, String>,
    index: &mut ProjectIndex,
) -> io::Result<std::collections::BTreeSet<String>> {
    let mut pending = vec![
        "src".to_owned(),
        "tests".into(),
        "benches".into(),
        "proofs".into(),
    ];
    let mut paths = std::collections::BTreeSet::new();
    while let Some(folder) = pending.pop() {
        if !disk::directory_exists(&root.join(&folder))? {
            continue;
        }
        let entries = match fs::read_dir(root.join(&folder)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid("non-UTF8 project path"))?;
            if name.starts_with('.') || name == "target" {
                continue;
            }
            let path = format!("{folder}/{name}");
            sync::validate_name(&path)?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(path);
            } else if !kind.is_file() {
                index
                    .issues
                    .insert(format!("{path} skipped non-regular entry"));
            } else if rust_source(&name) || hashes.contains_key(&path) {
                paths.insert(path);
            }
        }
    }
    paths.extend(hashes.keys().filter(|p| !p.contains('/')).cloned());
    Ok(paths)
}

fn inspect_paths(
    root: &Path,
    paths: std::collections::BTreeSet<String>,
    hashes: &mut BTreeMap<String, String>,
    index: &mut ProjectIndex,
) -> io::Result<()> {
    for (path, source) in &index.files {
        if !paths.contains(path) && !hashes.contains_key(path) && source.binding.is_some() {
            index
                .issues
                .insert(format!("{path} missing application file"));
            index
                .changes
                .insert(path.clone(), "missing application".into());
        }
    }
    let cache = SymbolCache::open(root);
    for path in paths {
        let Some(bytes) = disk::project_bytes(root, &path)? else {
            continue;
        };
        let hash = sync::digest(&bytes);
        let managed = hashes.remove(&path);
        if managed.as_ref().is_some_and(|h| h != &hash) {
            index
                .issues
                .insert(format!("{path} generated file changed"));
            index
                .changes
                .insert(path.clone(), "modified generated".into());
        }
        if rust_source(&path) {
            let source = index.files.entry(path.clone()).or_default();
            source.managed = managed.is_some();
            if let Some(starter) = source.binding.as_ref().and_then(|b| b.starter.as_ref()) {
                if starter == &hash {
                    index.issues.insert(format!("{path} unchanged starter"));
                } else {
                    index
                        .changes
                        .insert(path.clone(), "modified starter".into());
                }
            } else if managed.is_none() {
                index.changes.insert(path.clone(), "local".into());
            }
            match String::from_utf8(bytes) {
                Ok(text) => {
                    source.text = text;
                    source.readable = true;
                }
                Err(error) => {
                    index.issues.insert(format!("{path} {error}"));
                    continue;
                }
            }
            let parsed = match &cache {
                Some(cache) => cache.parse(&path, &hash, &source.text),
                None => symbols::parse(&path, &source.text),
            };
            match parsed {
                Ok(symbols) => {
                    if let Some(binding) = &source.binding
                        && let Some(name) = binding.name.strip_prefix("policy.")
                        && !symbols.iter().any(|s| s.name == name)
                    {
                        index.issues.insert(format!("{path} missing policy {name}"));
                    }
                    source.symbols = symbols;
                }
                Err(error) => {
                    index.issues.insert(format!("{path} {error}"));
                }
            }
        }
    }
    if let Some(cache) = cache {
        cache.finish();
    }
    for path in hashes.keys() {
        index
            .issues
            .insert(format!("{path} missing generated file"));
        index
            .changes
            .insert(path.clone(), "missing generated".into());
        if rust_source(path) {
            index.files.entry(path.clone()).or_default().managed = true;
        }
    }
    Ok(())
}

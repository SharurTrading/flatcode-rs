//! Move finished functions, helpers and imports when the architect regroups an application.
use super::{
    items::{self, combine, defines},
    pieces::{Source, identifiers, mentions, publish, redirect},
    render::{Files, Project},
};
use crate::adapters::projects::snapshot::invalid;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
};
use syn::{Item, Visibility};

#[derive(Default)]
pub(super) struct Placed {
    pub files: Files,
    pub retired: BTreeSet<String>,
}

/// Code on its way to another file.
struct Moving {
    names: Vec<String>,
    text: String,
}

/// Where the blueprint puts each function.
pub(super) struct Destinations<'a> {
    pub of: BTreeMap<&'a str, &'a str>,
    pub files: &'a BTreeMap<String, Vec<(String, String)>>,
    shared: BTreeSet<&'a str>,
    seeds: &'a Files,
}

impl<'a> Destinations<'a> {
    fn new(project: &'a Project) -> Self {
        let functions = || {
            project
                .handlers
                .iter()
                .flat_map(|(path, functions)| functions.iter().map(move |f| (path, f)))
        };
        Self {
            of: functions()
                .map(|(path, (name, _))| (name.as_str(), path.as_str()))
                .collect(),
            shared: functions()
                .filter(|(_, (_, stub))| stub.starts_with("pub(super)"))
                .map(|(_, (name, _))| name.as_str())
                .collect(),
            files: &project.handlers,
            seeds: &project.seeds,
        }
    }

    /// The formatted starting code for a module.
    fn starter(&self, path: &str) -> Result<String, String> {
        let bytes = self.seeds.get(path).ok_or("missing starter")?;
        String::from_utf8(bytes.clone()).map_err(|e| e.to_string())
    }

    /// Handlers take the session state first and shared functions are `pub(super)`, unlike other code.
    fn holds(&self, file: &syn::File) -> bool {
        file.items.iter().any(|item| {
            let Item::Fn(item) = item else { return false };
            let name = item.sig.ident.to_string();
            if self.shared.contains(name.as_str()) {
                return matches!(&item.vis, Visibility::Restricted(scope) if scope.path.is_ident("super"));
            }
            self.of.contains_key(name.as_str())
                && item.sig.inputs.first().is_some_and(takes_state)
        })
    }
}

/// A handler that ignores its state may name it `_`, so the type counts too.
fn takes_state(input: &syn::FnArg) -> bool {
    let syn::FnArg::Typed(input) = input else {
        return false;
    };
    let named = matches!(&*input.pat, syn::Pat::Ident(name) if name.ident == "state");
    let typed = matches!(&*input.ty, syn::Type::Reference(state)
        if matches!(&*state.elem, syn::Type::Path(state)
            if state.path.segments.last().is_some_and(|name| name.ident == "Changes" || name.ident == "Session")));
    named || typed
}

fn module(path: &str) -> String {
    let name = path.trim_start_matches("src/").trim_end_matches(".rs");
    format!("crate::{}", super::placement::rust_path(name))
}

#[derive(Default)]
struct Moves {
    /// What each regrouped file keeps.
    kept: BTreeMap<String, String>,
    moving: BTreeMap<String, Vec<Moving>>,
    renamed: Vec<(String, String)>,
}

impl Moves {
    fn take(
        &mut self,
        path: &str,
        text: &str,
        plan: &Destinations<'_>,
        retired: &mut BTreeSet<String>,
    ) -> Result<(), String> {
        let source = Source::read(text)?;
        let found: Vec<_> = source
            .pieces
            .iter()
            .filter_map(|piece| piece.name.clone())
            .filter(|name| plan.of.contains_key(name.as_str()))
            .collect();
        let homes: BTreeSet<_> = found.iter().map(|name| plan.of[name.as_str()]).collect();
        let stays = plan.files.contains_key(path);
        if stays && homes.iter().all(|home| *home == path) {
            return Ok(());
        }
        for name in found.iter().filter(|n| plan.shared.contains(n.as_str())) {
            let home = plan.of[name.as_str()];
            if home != path {
                self.renamed.push((
                    format!("{}::{name}", module(path)),
                    format!("{}::{name}", module(home)),
                ));
            }
        }
        if !stays {
            retired.insert(path.to_owned());
            if let [home] = homes.iter().copied().collect::<Vec<_>>().as_slice() {
                self.moving
                    .entry((*home).to_owned())
                    .or_default()
                    .push(Moving {
                        names: found,
                        text: text.to_owned(),
                    });
                return Ok(());
            }
        }
        let homes = source.homes(path, plan)?;
        let mut remaining = String::new();
        for (piece, home) in source.pieces.iter().zip(homes) {
            if home == path {
                remaining = format!("{remaining}\n\n{}", piece.text);
                continue;
            }
            let name = piece.name.clone().unwrap_or_default();
            let code = if plan.shared.contains(name.as_str()) {
                publish(piece, &name)?
            } else {
                piece.text.clone()
            };
            let local = |name: &str| plan.of.get(name) == Some(&home.as_str());
            self.moving.entry(home.clone()).or_default().push(Moving {
                names: vec![name],
                text: source.with_imports(&code, local),
            });
        }
        if stays {
            let body = source.with_imports(remaining.trim(), |_| false);
            self.kept.insert(
                path.to_owned(),
                format!("{}\n", format!("{}\n\n{body}", source.header).trim()),
            );
        }
        Ok(())
    }

    fn assemble(
        &mut self,
        path: &str,
        current: Option<&String>,
        plan: &Destinations<'_>,
    ) -> Result<String, String> {
        let kept = self.kept.remove(path);
        let mut moving = self.moving.remove(path).unwrap_or_default();
        let regrouped = kept.is_some() || !moving.is_empty();
        let mut text = kept.or_else(|| current.cloned()).unwrap_or_default();
        let starter = Source::read(&plan.starter(path)?)?;
        for (name, _) in &plan.files[path] {
            if defines(&text, name)? {
                continue;
            }
            let ready = moving.iter().position(|code| code.names.contains(name));
            text = if let Some(index) = ready {
                combine(&text, &self.without_self(path, &moving.remove(index)))?
            } else {
                let ready = starter
                    .pieces
                    .iter()
                    .find(|p| p.name.as_ref() == Some(name));
                combine(&text, &ready.ok_or("missing starter")?.text)?
            };
        }
        for code in moving {
            text = combine(&text, &code.text)?;
        }
        for (old, new) in &self.renamed {
            text = redirect(&text, old, new);
        }
        for name in plan.shared.iter().filter(|_| regrouped) {
            let home = module(plan.of[name]);
            if plan.of[name] != path
                && identifiers(&text).contains(name)
                && !mentions(&text, &format!("::{name}"))
            {
                text = combine(&text, &format!("use {home}::{name};\n"))?;
            }
        }
        Ok(text)
    }

    /// Joined files no longer import the shared functions they now define.
    fn without_self(&self, path: &str, code: &Moving) -> String {
        let home = module(path);
        self.renamed
            .iter()
            .filter(|(_, new)| new.rsplit_once("::").is_some_and(|(at, _)| at == home))
            .fold(code.text.clone(), |text, (old, _)| {
                text.replace(&format!("use {old};\n"), "")
            })
    }
}

/// Add missing functions to application files and move finished ones to their new module.
pub(super) fn place(
    root: &Path,
    project: &Project,
    historical: &BTreeSet<&str>,
) -> io::Result<Placed> {
    let plan = Destinations::new(project);
    let located = |path: &str, e: String| invalid(format!("{path}: {e}"));
    let mut placed = Placed::default();
    let mut moves = Moves::default();
    let mut sources = BTreeMap::new();
    for path in historical {
        let planned = plan.files.contains_key(*path);
        let named = |name: &&str| *path == format!("src/{name}.rs");
        if *path == "src/main.rs" || Path::new(path).extension().is_none_or(|kind| kind != "rs") {
            continue;
        }
        let Some(bytes) = super::sync::project_bytes(root, path)? else {
            continue;
        };
        let text = String::from_utf8(bytes).map_err(|_| invalid("expected UTF-8 source"))?;
        match items::parse(&text) {
            Ok(file) if planned || plan.holds(&file) => {
                moves
                    .take(path, &text, &plan, &mut placed.retired)
                    .map_err(|e| located(path, e))?;
            }
            Err(e) if planned || plan.of.keys().any(named) => {
                return Err(located(path, e));
            }
            _ => {}
        }
        sources.insert(*path, text);
    }
    for (path, functions) in plan.files {
        let current = sources.get(path.as_str());
        // A finished single-command file may re-export its handler. Deleted files are reported later.
        let single =
            matches!(functions.as_slice(), [(name, _)] if *path == format!("src/{name}.rs"));
        if historical.contains(path.as_str())
            && (current.is_none() || (single && !moves.moving.contains_key(path)))
        {
            continue;
        }
        let text = moves
            .assemble(path, current, &plan)
            .map_err(|e| located(path, e))?;
        if current != Some(&text) {
            placed.files.insert(path.clone(), text.into_bytes());
        }
    }
    Ok(placed)
}

//! Name the module, starting code and exports of each command handler and shared function.
use super::render::Project;
use crate::{
    adapters::projects::{library::is_reserved, snapshot::invalid},
    domain::blueprint::Blueprint,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    io,
};

/// Rust keywords make natural console commands, so only the generated identifier changes.
pub(super) fn handler(name: &str) -> String {
    if is_reserved(name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// The module file holding a function, without `src/` and `.rs`.
pub(super) fn module(plan: &Blueprint, name: &str) -> String {
    plan.section(name)
        .map_or_else(|| handler(name), str::to_owned)
}

pub(super) fn rust_path(module: &str) -> String {
    module.replace('/', "::")
}

/// Dispatch reaches a handler through the exports of its outermost module.
pub(super) fn exported(plan: &Blueprint, name: &str) -> String {
    let module = module(plan, name);
    let outer = module.split('/').next().unwrap_or(&module);
    format!("crate::{outer}::{}", handler(name))
}

/// Spell the app's records in full, so a starter compiles without an import.
fn qualified(plan: &Blueprint, signature: &str) -> String {
    let part_of_name = |c: char| c.is_alphanumeric() || c == '_';
    let mut text = String::new();
    let mut rest = signature.trim();
    while let Some(start) = rest.find(part_of_name) {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find(|c| !part_of_name(c)).unwrap_or(rest.len());
        if plan.records.contains_key(&rest[..end]) && !text.ends_with("::") {
            text.push_str("crate::domain::");
        }
        text.push_str(&rest[..end]);
        rest = &rest[end..];
    }
    text + rest
}

fn helper(name: &str, signature: &str) -> io::Result<String> {
    let invalid_signature = || {
        invalid(format!(
            "helpers.{name}: expected a signature such as \"(days: u64) -> u64\""
        ))
    };
    let declaration = format!("fn {name}{}", signature.trim());
    let function: syn::ItemFn =
        syn::parse_str(&format!("{declaration} {{}}")).map_err(|_| invalid_signature())?;
    let mut parameters = String::new();
    for input in &function.sig.inputs {
        match input {
            syn::FnArg::Typed(input) => match &*input.pat {
                syn::Pat::Ident(name) => {
                    let _ = write!(parameters, "{}, ", name.ident);
                }
                _ => return Err(invalid_signature()),
            },
            syn::FnArg::Receiver(_) => return Err(invalid_signature()),
        }
    }
    let optional = matches!(&function.sig.output, syn::ReturnType::Type(_, kind)
        if matches!(&**kind, syn::Type::Path(kind)
            if kind.path.segments.last().is_some_and(|last| last.ident == "Option")));
    let refusal = if optional { "#[must_use]\n" } else { "" };
    Ok(format!(
        "{refusal}pub(super) {declaration} {{\n    let _ = ({parameters});\n    todo!(\"implement {name}\")\n}}\n"
    ))
}

pub(super) fn validate(plan: &Blueprint) -> io::Result<()> {
    for section in plan.sections.keys() {
        if matches!(section.as_str(), "commands" | "lib" | "main")
            || section.starts_with("commands/")
            || plan.contracts.contains_key(section)
        {
            return Err(invalid(format!("reserved section {section}")));
        }
        for name in section.split('/') {
            super::render::check_name(name)?;
        }
    }
    for (name, signature) in &plan.helpers {
        super::render::check_name(name)?;
        helper(name, signature)?;
    }
    Ok(())
}

/// Starters mention the shared functions they can call, so an unused one never looks finished.
pub(super) fn shared_paths(plan: &Blueprint, module: &str) -> Vec<String> {
    plan.helpers_for(module)
        .map(|(home, name, _)| format!("crate::{}::{name}", rust_path(home)))
        .collect()
}

/// Tell a coder which shared functions its module can call.
pub(super) fn shared(plan: &Blueprint, module: &str) -> String {
    let mut text = String::new();
    for (home, name, signature) in plan.helpers_for(module) {
        if text.is_empty() {
            text.push_str("\nShared functions. Call one instead of repeating its calculation:");
        }
        let signature = qualified(plan, signature);
        let _ = write!(text, "\ncrate::{}::{name}{signature}", rust_path(home));
        if let Some(rule) = plan.rules.get(name) {
            let _ = write!(text, "\n{rule}");
        }
    }
    text
}

pub(super) fn helper_tasks(plan: &Blueprint, entries: &mut BTreeMap<String, String>) {
    for (name, signature) in &plan.helpers {
        let module = module(plan, name);
        let signature = qualified(plan, signature);
        let rule = plan
            .rules
            .get(name)
            .map_or_else(String::new, |rule| format!("Rule: {rule}\n"));
        entries.insert(
            format!("module.{name}"),
            format!(
                "src/{module}.rs | pub(super) fn {name}{signature}\n{rule}Other functions in this module call it. Edit target: {}::{name}.{}",
                rust_path(&module),
                super::helpers::guidance(plan)
            ),
        );
    }
}

impl Project {
    pub(super) fn add_handler(&mut self, module: &str, handler: String, stub: String) {
        self.handlers
            .entry(format!("src/{module}.rs"))
            .or_default()
            .push((handler, stub));
    }

    /// Write starters in reading order, exports-only `mod.rs` files and the root declarations.
    pub(super) fn seed_handlers(&mut self, plan: &Blueprint, root: &mut String) {
        for (name, signature) in &plan.helpers {
            if let Ok(stub) = helper(name, &qualified(plan, signature)) {
                self.add_handler(&module(plan, name), name.clone(), stub);
            }
        }
        let mut handlers = std::mem::take(&mut self.handlers);
        let mut outer = BTreeSet::new();
        let mut folders: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (path, functions) in &mut handlers {
            let module = path.trim_start_matches("src/").trim_end_matches(".rs");
            if let Some(listed) = plan.sections.get(module) {
                functions.sort_by_key(|(name, _)| listed.iter().position(|n| handler(n) == *name));
            }
            let stubs: Vec<_> = functions.iter().map(|(_, stub)| stub.as_str()).collect();
            self.seeds.insert(path.clone(), stubs.join("\n").into());
            self.exports.insert(path.clone());
            outer.insert(module.split('/').next().unwrap_or(module).to_owned());
            let mut child = module;
            while let Some((folder, name)) = child.rsplit_once('/') {
                folders
                    .entry(folder.to_owned())
                    .or_default()
                    .entry(name.to_owned())
                    .or_default()
                    .extend(
                        functions
                            .iter()
                            .map(|(name, _)| name)
                            .filter(|name| !plan.helpers.contains_key(*name))
                            .cloned(),
                    );
                child = folder;
            }
        }
        for name in outer {
            let _ = writeln!(root, "mod {name};");
        }
        for (folder, children) in folders {
            let mut source = String::new();
            for name in children.keys() {
                let _ = writeln!(source, "mod {name};");
            }
            source.push('\n');
            for (name, mut exports) in children {
                exports.sort_unstable();
                match exports.as_slice() {
                    [] => {}
                    [only] => {
                        let _ = writeln!(source, "pub(crate) use {name}::{only};");
                    }
                    several => {
                        let _ =
                            writeln!(source, "pub(crate) use {name}::{{{}}};", several.join(", "));
                    }
                }
            }
            self.add(format!("src/{folder}/mod.rs"), source);
        }
        self.handlers = handlers;
    }
}

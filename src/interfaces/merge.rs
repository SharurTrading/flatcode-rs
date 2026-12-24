//! Combine a blueprint with a change so an architect can write only what is new.
use std::io::{self, Write};
use std::process::ExitCode;
use toml_edit::{DocumentMut, Item, TableLike};

fn read(file: &str) -> Result<DocumentMut, String> {
    std::fs::read_to_string(file)
        .map_err(|e| format!("{file}: {e}"))?
        .parse()
        .map_err(|e| format!("{file}: {e}"))
}

/// New sections follow the originals instead of using line positions from another file.
fn detach(item: &mut Item) {
    if let Some(table) = item.as_table_mut() {
        table.set_position(None);
        for (_, child) in table.iter_mut() {
            detach(child);
        }
    }
}

fn same(left: &Item, right: &Item) -> bool {
    left.to_string().trim() == right.to_string().trim()
}

fn combine(
    base: &mut dyn TableLike,
    change: &dyn TableLike,
    path: &str,
    replaced: &mut Vec<String>,
) {
    for (name, item) in change.iter() {
        let place = format!("{path}{name}");
        if let Some(current) = base.get_mut(name) {
            if let (Some(section), Some(addition)) =
                (current.as_table_like_mut(), item.as_table_like())
            {
                combine(section, addition, &format!("{place}."), replaced);
                continue;
            }
            if !same(current, item) {
                *current = item.clone();
                replaced.push(place);
            }
            continue;
        }
        let mut addition = item.clone();
        detach(&mut addition);
        base.insert(name, addition);
        if let (Some(mut key), Some(original)) = (base.key_mut(name), change.key(name)) {
            *key.leaf_decor_mut() = original.leaf_decor().clone();
        }
    }
}

/// Drop the entries a change lists as `remove = ["scenarios.old_name"]`.
fn remove(base: &mut DocumentMut, change: &mut DocumentMut) -> Result<Vec<String>, String> {
    let Some(listed) = change.remove("remove") else {
        return Ok(Vec::new());
    };
    let entries = listed
        .as_array()
        .and_then(|entries| entries.iter().map(|entry| entry.as_str()).collect())
        .ok_or("remove: expected a list of entries such as [\"scenarios.old_name\"]")?;
    let mut removed = Vec::new();
    for entry in Vec::<&str>::into_iter(entries) {
        let missing = || format!("remove: the blueprint has no {entry}");
        let mut sections: Vec<_> = entry.split('.').collect();
        let name = sections.pop().ok_or_else(missing)?;
        let mut place: &mut dyn TableLike = base.as_table_mut();
        for section in sections {
            place = place
                .get_mut(section)
                .and_then(Item::as_table_like_mut)
                .ok_or_else(missing)?;
        }
        place.remove(name).ok_or_else(missing)?;
        removed.push(entry.to_owned());
    }
    Ok(removed)
}

pub(super) fn run(plan: &str, change: &str) -> ExitCode {
    let merged = read(plan).and_then(|mut base| {
        let mut change = read(change)?;
        let removed = remove(&mut base, &mut change)?;
        let mut replaced = Vec::new();
        combine(base.as_table_mut(), change.as_table(), "", &mut replaced);
        Ok((base.to_string(), removed, replaced))
    });
    super::projects::print_result(merged.map(|(text, removed, replaced)| {
        if !removed.is_empty() {
            let _ = writeln!(io::stderr().lock(), "Removed: {}", removed.join(", "));
        }
        if !replaced.is_empty() {
            let _ = writeln!(io::stderr().lock(), "Replaced: {}", replaced.join(", "));
        }
        text
    }))
}

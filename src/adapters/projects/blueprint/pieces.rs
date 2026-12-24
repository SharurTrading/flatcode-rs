//! Divide a source file into items that can move with their comments and imports.
use super::{
    items::{self, Import},
    relocate::Destinations,
};
use std::{collections::BTreeSet, fmt::Write as _};
use syn::{Visibility, spanned::Spanned as _};

/// An item with the comments above it.
pub(super) struct Piece {
    pub name: Option<String>,
    pub text: String,
}

pub(super) struct Source {
    pub header: String,
    imports: Vec<Import>,
    pub pieces: Vec<Piece>,
}

pub(super) fn identifiers(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect()
}

/// Split around a path, ignoring longer names such as `nearest_open` when looking for `nearest`.
fn around(text: &str, path: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for part in text.split(path) {
        let longer = part.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        match parts.last_mut().filter(|_| longer) {
            Some(last) => {
                last.push_str(path);
                last.push_str(part);
            }
            None => parts.push(part.to_owned()),
        }
    }
    parts
}

pub(super) fn mentions(text: &str, path: &str) -> bool {
    around(text, path).len() > 1
}

pub(super) fn redirect(text: &str, old: &str, new: &str) -> String {
    around(text, old).join(new)
}

impl Source {
    pub(super) fn read(text: &str) -> Result<Self, String> {
        let file = items::parse(text)?;
        let start = file.attrs.last().map_or(0, |a| a.span().byte_range().end);
        let part = |range| text.get(range).ok_or("invalid item span");
        let mut source = Self {
            header: part(0..start)?.to_owned(),
            imports: Vec::new(),
            pieces: Vec::new(),
        };
        let mut cursor = start;
        let mut comments = String::new();
        for item in &file.items {
            let range = item.span().byte_range();
            comments.push_str(part(cursor..range.start)?);
            cursor = range.end;
            if let Some(imports) = items::imported(item) {
                source.imports.extend(imports);
                continue;
            }
            let code = part(range)?;
            source.pieces.push(Piece {
                name: items::name(item),
                text: format!("{}{code}", comments.trim_start()),
            });
            comments.clear();
        }
        comments.push_str(part(cursor..text.len())?);
        if let Some(last) = source.pieces.last_mut() {
            last.text.push_str(comments.trim_end());
        }
        Ok(source)
    }

    /// An import nobody names may be a trait, so it follows every piece.
    pub(super) fn with_imports(&self, code: &str, skip: impl Fn(&str) -> bool) -> String {
        let used = identifiers(code);
        let anywhere: BTreeSet<_> = self
            .pieces
            .iter()
            .flat_map(|piece| identifiers(&piece.text))
            .collect();
        let mut text = String::new();
        for import in &self.imports {
            let name = import.name.as_str();
            if !skip(name) && (used.contains(name) || !anywhere.contains(name)) {
                let _ = writeln!(text, "use {};", import.path);
            }
        }
        format!("{text}\n{code}\n")
    }

    /// Choose a file for every piece. Private code follows the only file that needs it.
    pub(super) fn homes(&self, path: &str, plan: &Destinations<'_>) -> Result<Vec<String>, String> {
        let stays = plan.files.contains_key(path);
        let mut homes: Vec<BTreeSet<&str>> = self
            .pieces
            .iter()
            .map(|piece| {
                let planned = piece.name.as_deref().and_then(|name| plan.of.get(name));
                planned.into_iter().copied().collect()
            })
            .collect();
        loop {
            let before = homes.clone();
            for (index, piece) in self.pieces.iter().enumerate() {
                let Some(name) = piece.name.as_deref() else {
                    continue;
                };
                if plan.of.contains_key(name) {
                    continue;
                }
                let callers = self.pieces.iter().zip(&before).enumerate();
                homes[index] = callers
                    .filter(|(other, (caller, _))| {
                        *other != index && identifiers(&caller.text).contains(name)
                    })
                    .flat_map(|(_, (_, files))| files.iter().copied())
                    .collect();
            }
            if homes == before {
                break;
            }
        }
        homes
            .into_iter()
            .zip(&self.pieces)
            .map(|(files, piece)| {
                let name = piece.name.as_deref().unwrap_or("an unnamed item");
                let files: Vec<_> = files.into_iter().collect();
                match files.as_slice() {
                    [only] => Ok((*only).to_owned()),
                    [] if stays => Ok(path.to_owned()),
                    [] => Err(format!("{name} has no new home. Move it by hand first")),
                    several => Err(format!(
                        "{name} is needed by {}. Name it under [helpers] and list it in a section",
                        several.join(" and ")
                    )),
                }
            })
            .collect()
    }
}

/// A shared function was private while its callers sat beside it.
pub(super) fn publish(piece: &Piece, name: &str) -> Result<String, String> {
    let file = items::parse(&piece.text)?;
    let function = items::function(&file, name).ok_or("missing shared function")?;
    let mut text = piece.text.clone();
    if matches!(function.vis, Visibility::Inherited) {
        text.insert_str(function.sig.span().byte_range().start, "pub(super) ");
    }
    Ok(text)
}

//! Compare source with the scaffold and locate existing diagnostics without running a build.
use crate::application::navigation::{Entry, ProjectIndex};
use std::fmt::Write as _;

pub(super) fn changes(index: &ProjectIndex) -> String {
    let mut report = String::from(
        "Compared with generated files and initial starters. Local files have no baseline.\n",
    );
    if index.changes.is_empty() {
        report.push_str("No differences detected.");
    }
    for (path, status) in &index.changes {
        let _ = write!(report, "{status} {path}");
        if let Some(binding) = index.files.get(path).and_then(|f| f.binding.as_ref()) {
            let _ = write!(report, " {}", binding.name);
            let callers: Vec<_> = index
                .files
                .values()
                .filter_map(|file| file.binding.as_ref())
                .filter(|candidate| candidate.uses.contains(&binding.name))
                .map(|caller| caller.name.as_str())
                .collect();
            if !callers.is_empty() {
                let _ = write!(report, " | planned callers {}", callers.join(", "));
            }
        }
        report.push('\n');
    }
    if !index.changes.is_empty() {
        report.push_str("Check affected behavior again. No verification run.");
    }
    report
}

// Only match locations already in the index. A pasted diagnostic never selects a file to open.
fn location<'a>(index: &'a ProjectIndex, message: &str) -> Option<(Entry<'a>, usize)> {
    message.split_whitespace().find_map(|word| {
        let mut parts = word.trim_start_matches("./").split(':');
        let path = parts.next()?;
        let line = parts.next()?.parse::<usize>().ok().filter(|n| *n > 0)?;
        let (path, source) = index.files.get_key_value(path)?;
        let symbol = source
            .symbols
            .iter()
            .filter(|s| (s.line..=s.end_line).contains(&line))
            .min_by_key(|s| s.end_line.saturating_sub(s.line));
        Some((
            Entry {
                path,
                source,
                symbol,
            },
            line,
        ))
    })
}

pub(super) fn diagnose(index: &ProjectIndex, message: &str) -> Result<String, String> {
    let (entry, line) = location(index, message)
        .ok_or("include a project-relative location, for example src/main.rs:12:4")?;
    if !entry.source.readable
        || entry
            .source
            .text
            .lines()
            .nth(line.saturating_sub(1))
            .is_none()
    {
        return Err(format!(
            "{}:{line} unavailable. Check the current file.",
            entry.path
        ));
    }
    let mut report = format!(
        "{}:{line} | {} {}\n",
        entry.path,
        entry.kind(),
        entry.name()
    );
    if let Some(symbol) = entry.symbol {
        let _ = writeln!(report, "{}", symbol.signature);
    }
    if let Some(binding) = &entry.source.binding {
        let _ = writeln!(report, "Applied {}", binding.name);
    }
    let start = line.saturating_sub(3);
    for (offset, text) in entry.source.text.lines().enumerate().skip(start).take(5) {
        let number = offset.saturating_add(1);
        let marker = if number == line { '>' } else { ' ' };
        let _ = write!(report, "{marker} {number} ");
        let mut chars = text.chars();
        report.extend(chars.by_ref().take(240));
        if chars.next().is_some() {
            report.push('…');
        }
        report.push('\n');
    }
    let mut tests = index
        .affected(entry, true)
        .into_iter()
        .map(|(_, caller)| caller)
        .filter(|caller| caller.symbol.is_some_and(|s| s.test));
    for test in tests.by_ref().take(5) {
        let _ = writeln!(report, "Possible test {} {}", test.name(), test.location());
    }
    if tests.next().is_some() {
        let _ = writeln!(
            report,
            "More matches in flatcode tests {}",
            entry.location()
        );
    }
    report.push_str("Current source only. No checks run.");
    Ok(report)
}

//! Tolerate equivalent spellings at the CLI boundary. Replay uses canonical values only.

use crate::application::{Bindings, Pages};

const PAGE_HINT: &str = "expected four names, e.g. flatcode-dev preview numeric.floor_div full_pages_for_items item_count page_size pages. Omit all names for this default. Use names instead of example numbers.";

pub(super) fn normalize(args: &mut Vec<String>) -> Result<Option<String>, &'static str> {
    let (pin, first) = match args.first().map(String::as_str) {
        Some("assemble") => (1, 3),
        Some("preview" | "verify") => (1, 2),
        Some("registry") => match args.get(1).map(String::as_str) {
            Some("candidate" | "reuse") => (2, 4),
            Some("rerun") => (2, 5),
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    let Some(package) = args.get(pin) else {
        return Ok(None);
    };
    if args.len() <= first {
        return Ok(None);
    }
    if matches!(package.as_str(), "numeric.floor_div" | Pages::PIN) {
        let (names, notice) = page_names(&args[first..])?;
        args.truncate(first);
        args.extend(names);
        return Ok(notice);
    }
    Ok(None)
}

fn page_names(fields: &[String]) -> Result<(Vec<String>, Option<String>), &'static str> {
    if fields.iter().any(|name| name.trim().is_empty()) {
        return Err(PAGE_HINT);
    }
    let text = fields.join(" ");
    let text = text.trim();
    let mut names: Vec<_> = if let Some((function, rest)) = text.split_once('(') {
        let (params, result) = rest.split_once(')').ok_or(PAGE_HINT)?;
        let (count, size) = params.split_once(',').ok_or(PAGE_HINT)?;
        let result = result.trim().strip_prefix("->").ok_or(PAGE_HINT)?;
        vec![function.trim(), count.trim(), size.trim(), result.trim()]
    } else if text.contains(',') {
        text.split(',').map(str::trim).collect()
    } else {
        text.split_whitespace().collect()
    };
    let is_package = |name: &str| matches!(name, "numeric.floor_div" | Pages::PIN);
    if names.len() == 5 && is_package(names[0]) {
        names.remove(0);
    }
    let [function, count, size, result] = names.as_slice() else {
        return Err(PAGE_HINT);
    };
    let defaults = Bindings::job_list();
    if *function == defaults.function
        && let (Ok(items), Ok(width), Ok(pages)) = (
            count.parse::<u64>(),
            size.parse::<u64>(),
            result.parse::<u64>(),
        )
    {
        if items.checked_div(width) != Some(pages) {
            return Err(
                "example contradicts complete-page division or has a zero page size. Check the requested operation and values.",
            );
        }
        let notice = format!(
            "Read {items} / {width} = {pages} as an example. Using {}({}, {}) -> {}.",
            defaults.function, defaults.dividend, defaults.divisor, defaults.quotient
        );
        return Ok((
            vec![
                defaults.function,
                defaults.dividend,
                defaults.divisor,
                defaults.quotient,
            ],
            Some(notice),
        ));
    }
    if names.iter().any(|name| {
        name.is_empty()
            || name.starts_with(|c: char| c.is_ascii_digit())
            || name.contains(char::is_whitespace)
    }) {
        return Err(PAGE_HINT);
    }
    let (function, notice) = if is_package(function) {
        if *count != defaults.dividend
            || *size != defaults.divisor
            || !matches!(*result, "pages" | "full_pages")
        {
            return Err(PAGE_HINT);
        }
        let notice = format!(
            "Using the default job-list function {} for the repeated package ID.",
            defaults.function
        );
        (defaults.function, Some(notice))
    } else {
        ((*function).to_owned(), None)
    };
    Ok((
        vec![
            function,
            (*count).to_owned(),
            (*size).to_owned(),
            (*result).to_owned(),
        ],
        notice,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fields_cannot_be_dropped_from_positional_names() {
        let mut args = [
            "preview",
            "numeric.floor_div",
            "full_boxes",
            "",
            "units",
            "size",
            "boxes",
        ]
        .map(str::to_owned)
        .to_vec();
        assert!(normalize(&mut args).is_err());
    }

    #[test]
    fn replay_paths_are_never_normalized() {
        let mut args = ["replay", "--window-ms=45s"].map(str::to_owned).to_vec();
        normalize(&mut args).expect("replay path");
        assert_eq!(args, ["replay", "--window-ms=45s"]);
    }
}

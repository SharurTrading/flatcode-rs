//! Tolerate equivalent spellings at the CLI boundary. Replay uses canonical values only.

use crate::application::{Bindings, Pages};

const PAGE_HINT: &str = "expected four names, e.g. flatcode preview numeric.floor_div full_pages_for_items item_count page_size pages. Omit all names for this default. Use names instead of example numbers.";
const WINDOW_HINT: &str =
    "expected a positive duration, e.g. --window-ms 45000, --window-ms 45_000 or --window-ms 45s";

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
    if first == 3 && package.starts_with("job.") {
        if args[first..].iter().any(|arg| arg.trim().is_empty()) {
            return Err("expected nonempty job options");
        }
        let mut options = Vec::new();
        let mut fields = args[first..].iter().peekable();
        while let Some(flag) = fields.next() {
            let (key, value) = if let Some((key, value)) = flag.split_once('=') {
                (key, value)
            } else {
                (
                    flag.as_str(),
                    fields
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("missing value for job option")?
                        .as_str(),
                )
            };
            options.push(key.to_owned());
            if key == "--window-ms" {
                let unit = fields
                    .next_if(|next| !next.starts_with("--"))
                    .map_or("", String::as_str);
                options.push(milliseconds(value, unit)?.to_string());
            } else {
                options.push(value.to_owned());
            }
        }
        if options != args[first..] {
            args.truncate(first);
            args.extend(options);
        }
    }
    Ok(None)
}

fn milliseconds(value: &str, unit: &str) -> Result<u64, &'static str> {
    let raw = value.trim();
    let end = raw
        .find(|c: char| !c.is_ascii_digit() && c != '_')
        .unwrap_or(raw.len());
    let (digits, suffix) = raw.split_at(end);
    if !suffix.is_empty() && !unit.is_empty() {
        return Err(WINDOW_HINT);
    }
    let unit = if unit.is_empty() { suffix.trim() } else { unit };
    let scale = match unit.to_ascii_lowercase().as_str() {
        "" | "ms" | "millisecond" | "milliseconds" => 1,
        "s" | "sec" | "second" | "seconds" => 1_000,
        "min" | "minute" | "minutes" => 60_000,
        _ => return Err(WINDOW_HINT),
    };
    let mut groups = digits.split('_');
    let first = groups.next().ok_or(WINDOW_HINT)?;
    if first.is_empty()
        || (digits.contains('_') && first.len() > 3)
        || groups.any(|group| group.len() != 3)
    {
        return Err(WINDOW_HINT);
    }
    digits
        .replace('_', "")
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(scale))
        .filter(|n| *n > 0)
        .ok_or(WINDOW_HINT)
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
    fn exact_durations_normalize_without_rounding_or_overflow() {
        for value in ["45000", "45_000", "45000ms", "45s", "45 seconds"] {
            assert_eq!(milliseconds(value, ""), Ok(45_000));
        }
        assert_eq!(milliseconds("45", "sec"), Ok(45_000));
        for value in [
            "0",
            "-45",
            "+5",
            "1_2",
            "_123",
            "1__000",
            "45.5s",
            "45m",
            "45,000",
            "18446744073709552s",
        ] {
            assert!(milliseconds(value, "").is_err(), "{value}");
        }
        assert!(milliseconds("45s", "ms").is_err());
    }

    #[test]
    fn missing_fields_do_not_consume_other_options_or_disappear() {
        for input in [
            &["assemble", "job.egui", "out", "--title", "--window-ms=45s"][..],
            &["assemble", "job.runner", "out", "--window-ms", "45", ""],
            &[
                "preview",
                "numeric.floor_div",
                "full_boxes",
                "",
                "units",
                "size",
                "boxes",
            ],
        ] {
            let mut args = input.iter().map(|arg| (*arg).to_owned()).collect();
            assert!(normalize(&mut args).is_err());
        }
    }

    #[test]
    fn normalize_values_only_and_leave_replay_paths_alone() {
        for spelling in [
            "--window-ms=45s",
            "--window-ms=45000",
            "--window-ms=45_000ms",
        ] {
            let mut args = ["assemble", "job.egui", "45s", "--title", "45s", spelling]
                .map(str::to_owned)
                .to_vec();
            normalize(&mut args).expect("duration");
            assert_eq!(
                args,
                [
                    "assemble",
                    "job.egui",
                    "45s",
                    "--title",
                    "45s",
                    "--window-ms",
                    "45000"
                ]
            );
        }
        let mut args = ["replay", "--window-ms=45s"].map(str::to_owned).to_vec();
        normalize(&mut args).expect("replay path");
        assert_eq!(args, ["replay", "--window-ms=45s"]);
    }
}

//! Choose a deterministic unused label using an optional positive numeric suffix.

/// Choose a deterministic unused label using an optional positive numeric suffix.
///
/// An unused base label wins immediately; otherwise suffix search is bounded by `max_suffix`; comparisons are exact.
#[must_use]
pub fn first_available_numbered_label(
    base: &str,
    separator: &str,
    existing: &[&str],
    max_suffix: u64,
) -> Option<String> {
    let occupied: std::collections::BTreeSet<_> = existing.iter().copied().collect();
    if !occupied.contains(base) {
        return Some(base.to_owned());
    }
    for number in 1..=max_suffix {
        let candidate = format!("{base}{separator}{number}");
        if !occupied.contains(candidate.as_str()) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_first_available_suffix() {
        assert_eq!(
            first_available_numbered_label("draft", "-", &["draft", "draft-1", "draft-3"], 5),
            Some("draft-2".to_owned())
        );
    }

    #[test]
    fn uses_base_if_available_and_bounds_search() {
        assert_eq!(
            [
                first_available_numbered_label("draft", "-", &[], 0),
                first_available_numbered_label("draft", "-", &["draft", "draft-1"], 1)
            ],
            [Some("draft".to_owned()), None]
        );
    }
}

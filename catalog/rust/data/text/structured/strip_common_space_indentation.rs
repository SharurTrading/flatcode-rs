//! Remove the common ASCII-space indentation from nonblank lines while preserving borrowed views.

/// Remove the common ASCII-space indentation from nonblank lines while preserving borrowed views.
///
/// Blank lines are normalized to empty; tabs are treated as content, not expanded.
#[must_use]
pub fn strip_common_space_indentation<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let indentation = crate::common_indentation::common_indentation(lines);
    lines
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                ""
            } else {
                &line[indentation..]
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_shared_leading_spaces() {
        assert_eq!(
            strip_common_space_indentation(&["  a", "    b", " "]),
            vec!["a", "  b", ""]
        );
    }

    #[test]
    fn does_not_strip_tabs_as_spaces() {
        assert_eq!(
            strip_common_space_indentation(&["  a", "\tb"]),
            vec!["  a", "\tb"]
        );
    }
}

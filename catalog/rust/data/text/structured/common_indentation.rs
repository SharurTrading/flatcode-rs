//! Find the smallest indentation in spaces among nonblank lines.

/// Find the smallest indentation in spaces among nonblank lines.
///
/// Indentation consists of ASCII spaces; tabs count as content; whitespace-only lines are ignored.
#[must_use]
pub fn common_indentation(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.bytes().take_while(|&byte| byte == b' ').count())
        .min()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_blank_lines() {
        assert_eq!(common_indentation(&["  first", "", "    second", " "]), 2);
    }

    #[test]
    fn treats_tabs_as_content() {
        assert_eq!(common_indentation(&["  first", "\tsecond"]), 0);
    }
}

//! Wrap whitespace-delimited words to a requested Unicode scalar width.

/// Wrap whitespace-delimited words to a requested Unicode scalar width.
///
/// Collapses whitespace into single interword spaces; words longer than the width are rejected.
#[must_use]
pub fn word_wrap_scalar_count(text: &str, width: std::num::NonZeroUsize) -> Option<Vec<String>> {
    let width = width.get();
    let mut output = Vec::new();
    let mut current = String::new();
    let mut current_len = 0_usize;
    for word in text.split_whitespace() {
        let len = word.chars().count();
        if len > width {
            return None;
        }
        if current_len != 0 && current_len.checked_add(1)?.checked_add(len)? > width {
            output.push(std::mem::take(&mut current));
            current_len = 0;
        }
        if current_len != 0 {
            current.push(' ');
            current_len = current_len.checked_add(1)?;
        }
        current.push_str(word);
        current_len = current_len.checked_add(len)?;
    }
    if !current.is_empty() {
        output.push(current);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_word_boundaries() {
        assert_eq!(
            word_wrap_scalar_count(
                "one  two three",
                std::num::NonZeroUsize::new(7).expect("positive")
            ),
            Some(vec!["one two".to_owned(), "three".to_owned()])
        );
    }

    #[test]
    fn counts_scalars_and_rejects_wide_word() {
        assert_eq!(
            [
                word_wrap_scalar_count("日 é", std::num::NonZeroUsize::new(3).expect("positive")),
                word_wrap_scalar_count("abcd", std::num::NonZeroUsize::new(3).expect("positive"))
            ],
            [Some(vec!["日 é".to_owned()]), None]
        );
    }
}

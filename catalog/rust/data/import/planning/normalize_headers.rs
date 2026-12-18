//! Explicit ASCII case and padding normalization with collision detection.

use crate::header_index::{HeaderIndex, HeaderIndexError};

/// Trims ASCII whitespace and lowercases ASCII letters in each name.
///
/// # Errors
///
/// Rejects empty normalized names and collisions created by normalization.
pub fn normalize_headers(names: &[&str]) -> Result<Vec<String>, HeaderIndexError> {
    let normalized: Vec<_> = names
        .iter()
        .map(|name| name.trim_ascii().to_ascii_lowercase())
        .collect();
    let views: Vec<_> = normalized.iter().map(String::as_str).collect();
    HeaderIndex::new(&views)?;
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_lowercases_ascii_headers() {
        assert_eq!(
            normalize_headers(&[" ID ", "\tTITLE", "É"]),
            Ok(vec!["id".to_owned(), "title".to_owned(), "É".to_owned()])
        );
    }

    #[test]
    fn rejects_blank_duplicate_and_empty_headers_after_normalization() {
        assert_eq!(normalize_headers(&[" "]), Err(HeaderIndexError::Blank(0)));
        assert!(matches!(
            normalize_headers(&["ID", " id "]),
            Err(HeaderIndexError::Duplicate {
                first: 0,
                repeated: 1,
                ..
            })
        ));
        assert_eq!(normalize_headers(&[]), Err(HeaderIndexError::Empty));
    }
}

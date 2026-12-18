//! Validation of contiguous incremental synchronization pages.

/// Why a remote page cannot safely advance a synchronization cursor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangePageError {
    /// The advertised endpoint precedes the requested cursor.
    RegressedEndpoint,
    /// A sequence was missing, repeated or out of order.
    NonContiguous,
    /// A change exceeds the advertised endpoint.
    BeyondEndpoint,
    /// An empty page was returned even though changes remain.
    NoProgress,
}

/// Validates page revisions and returns the next cursor.
///
/// The advertised endpoint is the server's fixed upper watermark for this pull.
/// Content acceptance and cursor persistence are the caller's responsibility.
///
/// # Errors
///
/// Rejects regressing endpoints, noncontiguous sequences, changes beyond the
/// endpoint and empty pages that fail to advance an incomplete pull.
pub fn validate_change_page(
    cursor: u64,
    endpoint: u64,
    revisions: impl IntoIterator<Item = u64>,
) -> Result<u64, ChangePageError> {
    if endpoint < cursor {
        return Err(ChangePageError::RegressedEndpoint);
    }
    let mut next = cursor;
    for revision in revisions {
        if next.checked_add(1) != Some(revision) {
            return Err(ChangePageError::NonContiguous);
        }
        if revision > endpoint {
            return Err(ChangePageError::BeyondEndpoint);
        }
        next = revision;
    }
    if next == cursor && next < endpoint {
        return Err(ChangePageError::NoProgress);
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_contiguous_pages_and_empty_page_at_endpoint() {
        assert_eq!(validate_change_page(0, 4, [1, 2]), Ok(2));
        assert_eq!(validate_change_page(2, 4, [3, 4]), Ok(4));
        assert_eq!(validate_change_page(4, 4, []), Ok(4));
    }

    #[test]
    fn rejects_regressed_endpoints_gaps_duplicates_and_nonprogress() {
        assert_eq!(
            validate_change_page(4, 3, []),
            Err(ChangePageError::RegressedEndpoint)
        );
        assert_eq!(
            validate_change_page(1, 3, [3]),
            Err(ChangePageError::NonContiguous)
        );
        assert_eq!(
            validate_change_page(1, 3, [2, 2]),
            Err(ChangePageError::NonContiguous)
        );
        assert_eq!(
            validate_change_page(1, 3, [2, 3, 4]),
            Err(ChangePageError::BeyondEndpoint)
        );
        assert_eq!(
            validate_change_page(1, 3, []),
            Err(ChangePageError::NoProgress)
        );
    }

    #[test]
    fn maximum_endpoint_accepts_empty_page() {
        assert_eq!(validate_change_page(u64::MAX, u64::MAX, []), Ok(u64::MAX));
    }
}

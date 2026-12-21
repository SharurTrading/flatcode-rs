//! Calculate storage padding needed to align a complete header-plus-payload record.

/// Calculate storage padding needed to align a complete header-plus-payload record.
///
/// Returns padding only; total record length must fit u64.
#[must_use]
pub fn block_padding_length(
    payload_len: u64,
    header_len: u64,
    block_size: std::num::NonZeroU64,
) -> Option<u64> {
    let length = payload_len.checked_add(header_len)?;
    let remainder = length % block_size;
    let padding = if remainder == 0 {
        0
    } else {
        block_size.get().checked_sub(remainder)?
    };
    length.checked_add(padding)?;
    Some(padding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_for_header_in_alignment() {
        assert_eq!(
            block_padding_length(7, 2, std::num::NonZeroU64::new(8).expect("positive")),
            Some(7)
        );
    }

    #[test]
    fn rejects_overflowing_record() {
        assert_eq!(
            block_padding_length(u64::MAX, 0, std::num::NonZeroU64::new(8).expect("positive")),
            None
        );
    }
}

//! Build a padded row-stride raster buffer from equal-width row payloads.

/// Build a padded row-stride raster buffer from equal-width row payloads.
///
/// Stride must be at least payload width and all row payloads must match width; unused bytes receive the supplied padding value.
#[must_use]
pub fn raster_rows_to_stride(
    rows: &[&[u8]],
    payload_width: usize,
    stride: usize,
    padding: u8,
) -> Option<Vec<u8>> {
    if stride < payload_width || rows.iter().any(|row| row.len() != payload_width) {
        return None;
    }
    let total = rows.len().checked_mul(stride)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(total).ok()?;
    for row in rows {
        bytes.extend_from_slice(row);
        bytes.extend(std::iter::repeat_n(
            padding,
            stride.checked_sub(payload_width)?,
        ));
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_padding_after_each_row() {
        assert_eq!(
            raster_rows_to_stride(&[&[1, 2], &[3, 4]], 2, 3, 9),
            Some(vec![1, 2, 9, 3, 4, 9])
        );
    }

    #[test]
    fn rejects_ragged_payloads() {
        assert_eq!(raster_rows_to_stride(&[&[1, 2], &[3]], 2, 3, 0), None);
    }
}

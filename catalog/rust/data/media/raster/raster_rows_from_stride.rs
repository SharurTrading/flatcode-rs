//! Borrow image row payloads from a byte buffer containing stride padding.

/// Borrow image row payloads from a byte buffer containing stride padding.
///
/// Stride must be at least payload width and the byte buffer must contain exactly stride times height bytes.
#[must_use]
pub fn raster_rows_from_stride(
    bytes: &[u8],
    height: usize,
    payload_width: usize,
    stride: usize,
) -> Option<Vec<&[u8]>> {
    if stride < payload_width || height.checked_mul(stride)? != bytes.len() {
        return None;
    }
    let mut rows = Vec::new();
    rows.try_reserve_exact(height).ok()?;
    for row in 0..height {
        let start = row.checked_mul(stride)?;
        rows.push(bytes.get(start..start.checked_add(payload_width)?)?);
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_row_padding() {
        assert_eq!(
            raster_rows_from_stride(&[1, 2, 9, 3, 4, 9], 2, 2, 3),
            Some(vec![&[1, 2][..], &[3, 4][..]])
        );
    }

    #[test]
    fn rejects_inconsistent_stride_or_buffer_length() {
        assert_eq!(
            [
                raster_rows_from_stride(&[1], 1, 2, 1),
                raster_rows_from_stride(&[1], 2, 1, 1)
            ],
            [None, None]
        );
    }
}

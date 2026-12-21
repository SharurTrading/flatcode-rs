//! Recover unsigned coordinates from interleaved Morton bits.

/// Recover unsigned coordinates from interleaved Morton bits.
///
/// Even bit positions correspond to x, odd positions to y.
// Loop positions are below 32 and source bit positions are below 64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn morton_decode_2d(code: u64) -> (u32, u32) {
    let (mut x, mut y) = (0_u32, 0_u32);
    for position in 0..32 {
        if code & (1_u64 << (position * 2)) != 0 {
            x |= 1_u32 << position;
        }
        if code & (1_u64 << (position * 2 + 1)) != 0 {
            y |= 1_u32 << position;
        }
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_even_and_odd_positions() {
        assert_eq!(morton_decode_2d(13), (3, 2));
    }

    #[test]
    fn handles_full_width_code() {
        assert_eq!(morton_decode_2d(u64::MAX), (u32::MAX, u32::MAX));
    }
}

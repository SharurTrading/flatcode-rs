//! Interleave unsigned coordinates into a 64-bit Morton code.

/// Interleave unsigned coordinates into a 64-bit Morton code.
///
/// Least-significant x bits occupy even positions and y bits occupy odd positions.
// Loop positions are below 32 and the generated code bit positions are below 64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn morton_encode_2d(x: u32, y: u32) -> u64 {
    let mut code = 0_u64;
    for position in 0..32 {
        let x_bit = u64::from((x >> position) & 1);
        let y_bit = u64::from((y >> position) & 1);
        code |= x_bit << (position * 2);
        code |= y_bit << (position * 2 + 1);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaves_coordinate_bits_in_documented_order() {
        assert_eq!(morton_encode_2d(3, 2), 13);
    }

    #[test]
    fn supports_full_width_coordinates() {
        assert_eq!(morton_encode_2d(u32::MAX, u32::MAX), u64::MAX);
    }
}

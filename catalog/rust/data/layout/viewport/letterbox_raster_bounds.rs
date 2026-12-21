//! Place a fitted raster inside a container with centered integer padding.

/// Place a fitted raster inside a container with centered integer padding.
///
/// Returns (x, y, width, height); extra odd padding goes to the trailing side; source dimensions must be positive.
#[must_use]
pub fn letterbox_raster_bounds(
    source: (u32, u32),
    container: (u32, u32),
) -> Option<(u32, u32, u32, u32)> {
    let (width, height) = crate::aspect_fit_dimensions::aspect_fit_dimensions(source, container)?;
    let x = container.0.checked_sub(width)?.checked_div(2)?;
    let y = container.1.checked_sub(height)?.checked_div(2)?;
    Some((x, y, width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_wide_and_tall_rasters() {
        assert_eq!(
            [
                letterbox_raster_bounds((400, 200), (100, 100)),
                letterbox_raster_bounds((200, 400), (100, 100))
            ],
            [Some((0, 25, 100, 50)), Some((25, 0, 50, 100))]
        );
    }

    #[test]
    fn rejects_undefined_aspect_ratio() {
        assert_eq!(letterbox_raster_bounds((0, 5), (100, 100)), None);
    }
}

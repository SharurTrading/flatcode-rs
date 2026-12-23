//! Compare optimized layout lookups against direct scans.
// Generated rows and columns are small. Positions and pixel sums use widened arithmetic.
#![allow(clippy::arithmetic_side_effects)]
use crate::{
    fit_grid_cell_widths::fit_grid_cell_widths, fit_grid_columns::fit_grid_columns,
    grid_index::grid_index, row_at_height::row_at_height,
    variable_row_offsets::variable_row_offsets, visible_row_range::visible_row_range,
    wrap_grid_point::wrap_grid_point,
};
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};

#[test]
fn scrolled_rows_match_a_scan_including_hidden_rows() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<([u8; 12], u8, u8)>()
        .for_each(|&(heights, y, h)| {
            let heights = heights.map(|n| u32::from(n % 16));
            let offsets = variable_row_offsets(&heights);
            let viewport = u128::from(y)..u128::from(y) + u128::from(h);
            let visible = visible_row_range(&offsets, viewport.clone()).expect("sorted offsets");
            let mut pixels = Vec::new();
            for (row, height) in heights.iter().enumerate() {
                if *height > 0 {
                    assert_eq!(row_at_height(&offsets, offsets[row]), Some(row));
                }
                pixels.extend(std::iter::repeat_n(row, *height as usize));
            }
            assert_eq!(
                row_at_height(&offsets, y.into()),
                pixels.get(usize::from(y)).copied()
            );
            let mut rows = pixels.iter().skip(y.into()).take(h.into());
            if let Some(&first) = rows.next() {
                let last = rows.next_back().copied().unwrap_or(first);
                assert_eq!(visible, first..last + 1);
            } else {
                assert!(visible.is_empty());
            }
        });
}

#[test]
fn maximal_grid_columns_share_the_available_width() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u16, u8, u8)>()
        .for_each(|&(width, minimum, gap)| {
            let width = u64::from(width);
            let minimum = NonZeroU64::new(u64::from(minimum)).unwrap_or(NonZeroU64::MIN);
            let gap = u64::from(gap);
            let count = fit_grid_columns(width, minimum, gap);
            assert!((count + 1) * minimum.get() + count * gap > width);
            if count > 0 {
                let columns = NonZeroUsize::try_from(usize::try_from(count).expect("fits u16"))
                    .expect("positive");
                let cells = fit_grid_cell_widths(width, columns, gap).expect("grid fits");
                assert_eq!(cells.len(), columns.get());
                assert!(cells.iter().all(|&cell| cell >= minimum.get()));
                assert_eq!(cells.iter().sum::<u64>() + (count - 1) * gap, width);
                assert!(
                    cells
                        .windows(2)
                        .all(|pair| pair[0] >= pair[1] && pair[0] - pair[1] <= 1)
                );
            }
        });
}

#[test]
fn wrapped_coordinates_land_in_the_expected_grid_cell() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<((i64, i64), u16, u16)>()
        .for_each(|&(point, h, w)| {
            let rows = NonZeroU32::new(h.into()).unwrap_or(NonZeroU32::MIN);
            let columns = NonZeroU32::new(w.into()).unwrap_or(NonZeroU32::MIN);
            let (y, x) = wrap_grid_point(point, rows, columns);
            let height = i128::from(rows.get());
            let width = i128::from(columns.get());
            assert_eq!((i128::from(point.0) - i128::from(y)) % height, 0);
            assert_eq!((i128::from(point.1) - i128::from(x)) % width, 0);
            let stride = NonZeroUsize::try_from(columns.get() as usize).expect("positive");
            let row = usize::try_from(y).expect("nonnegative");
            let col = usize::try_from(x).expect("nonnegative");
            assert_eq!(
                grid_index(row, col, stride, rows.get() as usize),
                Some(row * stride.get() + col)
            );
        });
}

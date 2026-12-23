modules! {
    "data.manhattan_distance@0.1.0" => "manhattan_distance.rs" {
        binding: stringify!(use app_components::manhattan_distance::manhattan_distance;),
        interface: "manhattan_distance(left: (i32, i32), right: (i32, i32)) -> u64",
        name: "Manhattan distance",
        purpose: "Measure orthogonal grid travel distance between two points.",
        assumption: "Each coordinate is a signed 32-bit unit; diagonal moves count as two moves.",
        example: "manhattan_distance(left, right)",
        requires: &[],
        aliases: &["manhattan distance"],
    }
    "data.chebyshev_distance@0.1.0" => "chebyshev_distance.rs" {
        binding: stringify!(use app_components::chebyshev_distance::chebyshev_distance;),
        interface: "chebyshev_distance(left: (i32, i32), right: (i32, i32)) -> u32",
        name: "Chebyshev distance",
        purpose: "Measure the number of grid moves when diagonal and orthogonal moves have equal cost.",
        assumption: "Both coordinates use the same integer unit.",
        example: "chebyshev_distance(left, right)",
        requires: &[],
        aliases: &["chebyshev distance"],
    }
    "data.grid_index@0.1.0" => "grid_index.rs" {
        proof: ("grid_index.verus", "exact row-major address with exclusive coordinate bounds and overflow rejection"),
        binding: stringify!(use app_components::grid_index::grid_index;),
        interface: "grid_index(row: usize, column: usize, width: std::num::NonZeroUsize, height: usize) -> Option<usize>",
        name: "Grid index",
        purpose: "Convert row and column coordinates to an addressable row-major index.",
        assumption: "Coordinates are zero-based and bounds are exclusive.",
        example: "grid_index(row, column, width, height)",
        requires: &[],
        aliases: &["grid index"],
    }
    "data.grid_neighborhood@0.1.0" => "grid_neighborhood.rs" {
        binding: stringify!(use app_components::grid_neighborhood::grid_neighborhood;),
        interface: "grid_neighborhood(row: usize, column: usize, rows: usize, columns: usize) -> Option<Vec<(usize, usize)>>",
        name: "Grid neighborhood",
        purpose: "Enumerate valid four-connected neighbors of a grid cell in row-major order.",
        assumption: "Rows and columns are zero-based; the input cell must exist.",
        example: "grid_neighborhood(row, column, rows, columns)",
        requires: &[],
        aliases: &["grid neighborhood"],
    }
    "data.rotate_grid_clockwise@0.1.0" => "rotate_grid_clockwise.rs" {
        binding: stringify!(use app_components::rotate_grid_clockwise::rotate_grid_clockwise;),
        interface: "rotate_grid_clockwise<T: Copy>(cells: &[T], rows: usize, columns: usize) -> Option<Vec<T>>",
        name: "Rotate grid clockwise",
        purpose: "Rotate a rectangular row-major grid clockwise by a quarter turn.",
        assumption: "Input length must equal rows times columns; output has swapped dimensions.",
        example: "rotate_grid_clockwise(&cells, rows, columns)",
        requires: &[],
        aliases: &["rotate grid clockwise"],
    }
    "data.transpose_grid@0.1.0" => "transpose_grid.rs" {
        binding: stringify!(use app_components::transpose_grid::transpose_grid;),
        interface: "transpose_grid<T: Copy>(cells: &[T], rows: usize, columns: usize) -> Option<Vec<T>>",
        name: "Transpose grid",
        purpose: "Transpose a rectangular row-major matrix into another row-major matrix.",
        assumption: "Input length must exactly match dimensions; output has swapped rows and columns.",
        example: "transpose_grid(&cells, rows, columns)",
        requires: &[],
        aliases: &["transpose grid"],
    }
    "data.flatten_ragged_rows@0.1.0" => "flatten_ragged_rows.rs" {
        binding: stringify!(use app_components::flatten_ragged_rows::flatten_ragged_rows;),
        interface: "flatten_ragged_rows<T: Copy>(rows: &[&[T]]) -> Result<(Vec<T>, Vec<usize>), std::collections::TryReserveError>",
        name: "Flatten ragged rows",
        purpose: "Flatten ragged rows into a single value buffer and row offsets.",
        assumption: "Offsets include a sentinel end position; equal neighboring offsets represent empty rows.",
        example: "flatten_ragged_rows(&rows)",
        requires: &[],
        aliases: &["flatten ragged rows"],
    }
    "data.borrow_ragged_rows@0.1.0" => "borrow_ragged_rows.rs" {
        binding: stringify!(use app_components::borrow_ragged_rows::borrow_ragged_rows;),
        interface: "borrow_ragged_rows<'a, T>(data: &'a [T], offsets: &[usize]) -> Option<Vec<&'a [T]>>",
        name: "Borrow ragged rows",
        purpose: "Reconstruct borrowed ragged rows from a flat buffer and validated boundary offsets.",
        assumption: "Offsets must begin at zero, end at data length, and be monotonic.",
        example: "borrow_ragged_rows(&data, &offsets)",
        requires: &[],
        aliases: &["borrow ragged rows"],
    }
    "data.wrap_grid_point@0.1.0" => "wrap_grid_point.rs" {
        binding: stringify!(use app_components::wrap_grid_point::wrap_grid_point;),
        interface: "wrap_grid_point(position: (i64, i64), rows: std::num::NonZeroU32, columns: std::num::NonZeroU32) -> (i64, i64)",
        name: "Wrap grid point",
        purpose: "Map an integer grid coordinate into a toroidal grid.",
        assumption: "Dimensions are positive; negative coordinates wrap around instead of clamping.",
        example: "wrap_grid_point(position, rows, columns)",
        requires: &[],
        aliases: &["wrap grid point"],
    }
    "data.covering_grid_tiles@0.1.0" => "covering_grid_tiles.rs" {
        binding: stringify!(use app_components::covering_grid_tiles::covering_grid_tiles;),
        interface: "covering_grid_tiles(area:(i32,i32,i32,i32),tile:std::num::NonZeroU32)->Option<(std::ops::Range<i64>,std::ops::Range<i64>)>",
        name: "Covering grid tiles",
        purpose: "Find half-open grid tile index ranges that cover a nonempty axis-aligned rectangle.",
        assumption: "Coordinates are integer units, tile size positive, grid origin zero; inverted or empty rectangles have no tile coverage.",
        example: "covering_grid_tiles(area, tile)",
        requires: &[],
        aliases: &["covering grid tiles"],
    }
}

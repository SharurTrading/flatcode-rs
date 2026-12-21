modules! {
    "data.checked_matrix_product@0.1.0" => "checked_matrix_product.rs" {
        binding: stringify!(use app_components::checked_matrix_product::checked_matrix_product;),
        interface: "checked_matrix_product(left:&[i32],left_shape:(usize,usize),right:&[i32],right_shape:(usize,usize),max_cells:usize)->Result<Vec<i128>,MatrixError>",
        name: "Checked matrix product",
        purpose: "Multiply two rectangular row-major integer matrices with checked dimensions and accumulation.",
        assumption: "Shapes must conform and match supplied buffers; output cell count must fit the explicit limit; zero dimensions are accepted.",
        example: "checked_matrix_product(&left, left_shape, &right, right_shape, max_cells)",
        requires: &[],
        aliases: &["checked matrix product", "matrix multiplication"],
    }
    "data.matrix_diagonal@0.1.0" => "matrix_diagonal.rs" {
        binding: stringify!(use app_components::matrix_diagonal::matrix_diagonal;),
        interface: "matrix_diagonal<T>(cells: &[T], side: usize, offset: i64) -> Option<Vec<&T>>",
        name: "Matrix diagonal",
        purpose: "Borrow one diagonal from a square row-major matrix.",
        assumption: "Offset zero is the main diagonal; positive offsets select upper diagonals and negative offsets lower diagonals; nonexistent offsets yield an empty diagonal.",
        example: "matrix_diagonal(&cells, side, offset)",
        requires: &[],
        aliases: &["matrix diagonal"],
    }
    "data.matrix_is_symmetric@0.1.0" => "matrix_is_symmetric.rs" {
        binding: stringify!(use app_components::matrix_is_symmetric::matrix_is_symmetric;),
        interface: "matrix_is_symmetric<T: Eq>(cells: &[T], side: usize) -> Option<bool>",
        name: "Matrix is symmetric",
        purpose: "Check whether a square row-major matrix equals its transpose.",
        assumption: "Source length must exactly match the square dimension.",
        example: "matrix_is_symmetric(&cells, side)",
        requires: &[],
        aliases: &["matrix is symmetric"],
    }
    "data.matrix_trace@0.1.0" => "matrix_trace.rs" {
        binding: stringify!(use app_components::matrix_trace::matrix_trace;),
        interface: "matrix_trace(cells: &[i64], side: usize) -> Option<i128>",
        name: "Matrix trace",
        purpose: "Sum the main diagonal of a square row-major matrix with widened arithmetic.",
        assumption: "Source length must exactly match the square dimensions; empty square has trace zero.",
        example: "matrix_trace(&cells, side)",
        requires: &[],
        aliases: &["matrix trace"],
    }
    "data.matrix_outer_product@0.1.0" => "matrix_outer_product.rs" {
        binding: stringify!(use app_components::matrix_outer_product::matrix_outer_product;),
        interface: "matrix_outer_product(left: &[i32], right: &[i32], limit: usize) -> Option<Vec<i64>>",
        name: "Matrix outer product",
        purpose: "Compute a rectangular outer product from two integer vectors.",
        assumption: "Output uses row-major order and caller-supplied element limit; individual i32 products fit i64.",
        example: "matrix_outer_product(&left, &right, limit)",
        requires: &[],
        aliases: &["matrix outer product"],
    }
    "data.sparse_matrix_vector@0.1.0" => "sparse_matrix_vector.rs" {
        binding: stringify!(use app_components::sparse_matrix_vector::sparse_matrix_vector;),
        interface: "sparse_matrix_vector(rows: usize, columns: usize, entries: &[(usize, usize, i32)], vector: &[i32]) -> Option<Vec<i128>>",
        name: "Sparse matrix vector",
        purpose: "Multiply a sparse coordinate matrix by a dense vector.",
        assumption: "Entries may be unordered; repeated coordinates are additive; all indexes and dimensions must be valid; the result allocation must be reservable.",
        example: "sparse_matrix_vector(rows, columns, &entries, &vector)",
        requires: &[],
        aliases: &["sparse matrix vector"],
    }
    "data.sparse_to_csr@0.1.0" => "sparse_to_csr.rs" {
        binding: stringify!(use app_components::sparse_to_csr::sparse_to_csr;),
        interface: "sparse_to_csr(rows: usize, columns: usize, entries: &[(usize, usize, i64)]) -> Option<(Vec<usize>, Vec<usize>, Vec<i64>)>",
        name: "Sparse to CSR",
        purpose: "Canonicalize sparse coordinates into compressed sparse row buffers.",
        assumption: "Rows and columns are validated; duplicate coordinate values are summed independently of input order in widened arithmetic; final totals must fit i64; zero totals are omitted; row-offset allocation must be reservable.",
        example: "sparse_to_csr(rows, columns, &entries)",
        requires: &[],
        aliases: &["sparse to csr"],
    }
    "data.row_major_nd_offset@0.1.0" => "row_major_nd_offset.rs" {
        binding: stringify!(use app_components::row_major_nd_offset::row_major_nd_offset;),
        interface: "row_major_nd_offset(shape: &[usize], coordinates: &[usize]) -> Option<usize>",
        name: "Row major n-dimensional offset",
        purpose: "Compute the flattened row-major offset of an arbitrary-dimensional integer coordinate.",
        assumption: "Coordinate count must equal shape rank; each coordinate is below its dimension; total cell count must fit usize; rank zero represents one scalar at offset zero.",
        example: "row_major_nd_offset(&shape, &coordinates)",
        requires: &[],
        aliases: &["row major nd offset"],
    }
    "data.broadcast_shape@0.1.0" => "broadcast_shape.rs" {
        binding: stringify!(use app_components::broadcast_shape::broadcast_shape;),
        interface: "broadcast_shape(left: &[usize], right: &[usize]) -> Option<Vec<usize>>",
        name: "Broadcast shape",
        purpose: "Determine the common broadcast shape for two trailing-aligned multidimensional arrays.",
        assumption: "Aligned dimensions must be equal or one must be one; zero with one broadcasts to zero.",
        example: "broadcast_shape(&left, &right)",
        requires: &[],
        aliases: &["broadcast shape"],
    }
}

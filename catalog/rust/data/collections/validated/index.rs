modules! {
    "data.nonempty_vec@0.1.0" => "nonempty_vec.rs" {
        binding: stringify!(use app_components::nonempty_vec::NonEmptyVec;),
        interface: "NonEmptyVec<T>::new(first), try_from(Vec<T>), first(), last(), try_push(value), pop_tail(), as_slice(), into_vec()",
        name: "Nonempty vec",
        purpose: "Keep a nonempty owned collection nonempty across construction and mutation.",
        assumption: "Construction from an empty vector is rejected with the original allocation; removal cannot discard the final element.",
        example: "NonEmptyVec::new(first)",
        requires: &[],
        aliases: &["nonempty vec"],
    }
    "data.sorted_unique_vec@0.1.0" => "sorted_unique_vec.rs" {
        binding: stringify!(use app_components::sorted_unique_vec::SortedUniqueVec;),
        interface: "SortedUniqueVec<T>::try_from(Vec<T>), as_slice(), get(value), try_insert(value), remove(value), into_vec()",
        name: "Sorted unique vec",
        purpose: "Maintain an owned sorted collection with distinct values across construction and insertion.",
        assumption: "Values must retain stable lawful ordering. Conversion rejects nonascending or equal adjacent values without modifying the original vector; duplicate insertion returns the incoming value.",
        example: "SortedUniqueVec::try_from(values)",
        requires: &[],
        aliases: &["sorted unique vec"],
    }
    "data.validated_sorted_slice@0.1.0" => "validated_sorted_slice.rs" {
        binding: stringify!(use app_components::validated_sorted_slice::ValidatedSortedSlice;),
        interface: "ValidatedSortedSlice<'a,T>::new(values:&'a[T])->Result<Self,UnsortedAt>, equal_range(&T), get(&T)->Option<&'a T>, lower_bound(&T), upper_bound(&T)",
        name: "Validated sorted slice",
        purpose: "Borrow an ascending slice after validating its order once, then reuse the invariant for binary queries.",
        assumption: "Repeated equal values are allowed and ordering-relevant state stays unchanged throughout the borrow; failed construction reports the first descending adjacent pair.",
        example: "ValidatedSortedSlice::new(&values)",
        requires: &[],
        aliases: &["validated sorted slice"],
    }
    "data.borrowed_key_index@0.1.0" => "borrowed_key_index.rs" {
        binding: stringify!(use app_components::borrowed_key_index::BorrowedKeyIndex;),
        interface: "BorrowedKeyIndex<'a,K,T>::new(rows:&'a[T],max_rows,key)->Result<Self,IndexError>, rows(&K)->impl Iterator<Item=&'a T>, unique(&K)->Result<Option<&'a T>,AmbiguousKey>",
        name: "Borrowed key index",
        purpose: "Retain a validated borrowed row index with stable ordering within repeated keys.",
        assumption: "Index keys are projected exactly once from each row and remain stable with the borrowed row data; ambiguous unique lookup is distinct from valid missing key.",
        example: "BorrowedKeyIndex::new(&rows, max_rows, key)",
        requires: &[],
        aliases: &["borrowed key index"],
    }
    "data.borrowed_selection@0.1.0" => "borrowed_selection.rs" {
        binding: stringify!(use app_components::borrowed_selection::BorrowedSelection;),
        interface: "BorrowedSelection<'a,T>::new(values:&'a[T],positions:&'a[usize],max_positions)->Result<Self,SelectionError>, get(index)->Option<&'a T>, iter()",
        name: "Borrowed selection",
        purpose: "Create a validated borrowed subset view with caller-specified row order and distinct positions.",
        assumption: "Original data and position map remain borrowed; positions must refer to distinct existing data items.",
        example: "BorrowedSelection::new(&values, &positions, max_positions)",
        requires: &[],
        aliases: &["borrowed selection"],
    }
    "data.disjoint_mut_selection@0.1.0" => "disjoint_mut_selection.rs" {
        binding: stringify!(use app_components::disjoint_mut_selection::DisjointMutSelection;),
        interface: "DisjointMutSelection<'a,T>::new(source:&'a mut[T],indexes:&[usize],max_indexes)->Result<Self,MutSelectionError>, iter_mut(), into_values()->impl Iterator<Item=&'a mut T>",
        name: "Disjoint mut selection",
        purpose: "Borrow an arbitrary number of distinct source elements mutably in caller-specified order without unsafe code.",
        assumption: "Positions must be distinct and inside the source; validation and fallible storage reservation precede mutable borrowing.",
        example: "DisjointMutSelection::new(&mut source, &indexes, max_indexes)",
        requires: &[],
        aliases: &["disjoint mut selection", "disjoint mutable borrows"],
    }
    "data.disjoint_map_values@0.1.0" => "disjoint_map_values.rs" {
        binding: stringify!(use app_components::disjoint_map_values::DisjointMapValues;),
        interface: "DisjointMapValues<'a,V>::new(map:&'a mut BTreeMap<K,V>,keys:&[K],max_keys)->Result<Self,MapSelectionError>, into_values(), iter_mut()",
        name: "Disjoint map values",
        purpose: "Borrow several distinct values from an ordered map simultaneously while preserving the caller's key order.",
        assumption: "Keys must exist and have stable lawful ordering; repeated requests are invalid; values remain owned by the original map.",
        example: "DisjointMapValues::new(&mut map, &keys, max_keys)",
        requires: &[],
        aliases: &["disjoint map values"],
    }
    "data.disjoint_slice_ranges@0.1.0" => "disjoint_slice_ranges.rs" {
        binding: stringify!(use app_components::disjoint_slice_ranges::DisjointSliceRanges;),
        interface: "DisjointSliceRanges<'a,T>::new(source:&'a mut[T],spans:&[Range<usize>],max_spans)->Result<Self,SliceRangeError>, into_slices(), iter_mut()",
        name: "Disjoint slice ranges",
        purpose: "Borrow multiple nonoverlapping mutable slice ranges safely in caller-specified order.",
        assumption: "Ranges must be non-inverted and within the slice; nonempty ranges must not overlap; empty ranges are permitted at boundaries but not within another range.",
        example: "DisjointSliceRanges::new(&mut source, &spans, max_spans)",
        requires: &[],
        aliases: &["disjoint slice ranges"],
    }
    "data.row_major_shape@0.1.0" => "row_major_shape.rs" {
        binding: stringify!(use app_components::row_major_shape::RowMajorShape;),
        interface: "RowMajorShape<N>::new(dimensions:[usize;N],max_cells)->Result<Self,ShapeError>, dimensions(), len(), offset([usize;N])->Result<usize,CoordinateError>, coordinates(index), bind(slice)->Result<RowMajorView<T,N>,ShapeMismatch>",
        name: "Row major shape",
        purpose: "Validate a row-major array shape once and reuse exact checked offsets and borrowed views.",
        assumption: "Dimension rank is a const generic; dimensions and strides must be representable and total cells fit caller budget. Rank zero represents one scalar.",
        example: "RowMajorShape::new(dimensions, max_cells)",
        requires: &[],
        aliases: &["row major shape"],
    }
}

modules! {
    "storage.segment_offset_plan@0.1.0" => "segment_offset_plan.rs" {
        binding: stringify!(use app_components::segment_offset_plan::segment_offset_plan;),
        interface: "segment_offset_plan(lengths: &[u64], alignment: std::num::NonZeroU64) -> Option<Vec<std::ops::Range<u64>>>",
        name: "Segment offset plan",
        purpose: "Plan byte ranges for consecutive aligned segments, leaving required padding between segments.",
        assumption: "Each segment begins at a multiple of alignment; zero-length segments are allowed; overflow is rejected.",
        example: "segment_offset_plan(&lengths, alignment)",
        requires: &[],
        aliases: &["segment offset plan"],
    }
    "storage.intersect_file_spans@0.1.0" => "intersect_file_spans.rs" {
        binding: stringify!(use app_components::intersect_file_spans::intersect_file_spans;),
        interface: "intersect_file_spans(request: std::ops::Range<u64>, chunks: &[std::ops::Range<u64>]) -> Option<Vec<(usize, std::ops::Range<u64>)>>",
        name: "Intersect file spans",
        purpose: "Map a contiguous read request onto local positions within ordered file segments.",
        assumption: "Chunk ranges must be non-overlapping, ascending and non-inverted; gaps are allowed.",
        example: "intersect_file_spans(request, &chunks)",
        requires: &[],
        aliases: &["intersect file spans"],
    }
    "storage.sparse_extent_coverage@0.1.0" => "sparse_extent_coverage.rs" {
        binding: stringify!(use app_components::sparse_extent_coverage::sparse_extent_coverage;),
        interface: "sparse_extent_coverage(file_size: u64, extents: &[std::ops::Range<u64>]) -> Option<(u64, u64)>",
        name: "Sparse extent coverage",
        purpose: "Count occupied and unoccupied bytes in an ordered sparse file extent map.",
        assumption: "Extents must be disjoint nonempty half-open ranges within the file.",
        example: "sparse_extent_coverage(file_size, &extents)",
        requires: &[],
        aliases: &["sparse extent coverage"],
    }
    "storage.sorted_byte_patch@0.1.0" => "sorted_byte_patch.rs" {
        binding: stringify!(use app_components::sorted_byte_patch::sorted_byte_patch;),
        interface: "sorted_byte_patch<T: Copy>(original: &[T], edits: &[(std::ops::Range<usize>, &[T])]) -> Option<Vec<T>>",
        name: "Sorted byte patch",
        purpose: "Apply nonoverlapping replacements indexed in the original sequence.",
        assumption: "Edit ranges must be ascending and within original; empty ranges insert; order of equal-position insertions is preserved.",
        example: "sorted_byte_patch(&original, &edits)",
        requires: &[],
        aliases: &["sorted byte patch"],
    }
    "storage.take_length_prefixed_record@0.1.0" => "take_length_prefixed_record.rs" {
        binding: stringify!(use app_components::take_length_prefixed_record::take_length_prefixed_record;),
        interface: "take_length_prefixed_record(bytes: &[u8], ceiling: usize) -> Option<(&[u8], &[u8])>",
        name: "Take length prefixed record",
        purpose: "Read one little-endian 32-bit-length-prefixed payload and retain the remaining input.",
        assumption: "Truncated records or lengths above the caller's ceiling are rejected.",
        example: "take_length_prefixed_record(&bytes, ceiling)",
        requires: &[],
        aliases: &["take length prefixed record"],
    }
    "storage.block_padding_length@0.1.0" => "block_padding_length.rs" {
        binding: stringify!(use app_components::block_padding_length::block_padding_length;),
        interface: "block_padding_length(payload_len: u64, header_len: u64, block_size: std::num::NonZeroU64) -> Option<u64>",
        name: "Block padding length",
        purpose: "Calculate storage padding needed to align a complete header-plus-payload record.",
        assumption: "Returns padding only; total record length must fit u64.",
        example: "block_padding_length(payload_len, header_len, block_size)",
        requires: &[],
        aliases: &["block padding length"],
    }
    "storage.file_part_span@0.1.0" => "file_part_span.rs" {
        binding: stringify!(use app_components::file_part_span::file_part_span;),
        interface: "file_part_span(total_bytes: u64, part_bytes: std::num::NonZeroU64, part_index: u64) -> Option<std::ops::Range<u64>>",
        name: "File part span",
        purpose: "Calculate the byte span for a fixed-size part of a file.",
        assumption: "Part index is zero-based; the final part can be shorter; a part starting at EOF is absent.",
        example: "file_part_span(total_bytes, part_bytes, part_index)",
        requires: &[],
        aliases: &["file part span"],
    }
    "storage.page_map@0.1.0" => "page_map.rs" {
        binding: stringify!(use app_components::page_map::PageMap;),
        interface: "PageMap::new(page_count), allocate(logical) -> Result<u32, PageMapError>, free(logical), translate(logical)",
        name: "Logical to physical page map",
        purpose: "Allocate physical pages from a fixed pool, reusing the lowest freed page first.",
        assumption: "Logical ids are unbounded; the physical pool is fixed at construction.",
        example: "Track which file pages hold record pages.",
        requires: &[],
        aliases: &["page map", "page table", "page allocation"],
    }
    "storage.bloom_filter@0.1.0" => "bloom_filter.rs" {
        binding: stringify!(use app_components::bloom_filter::BloomFilter;),
        interface: "BloomFilter::new(bit_count, hash_count), insert_hash(hash), may_contain_hash(hash), set_bits(), fill_bp()",
        name: "Bloom filter",
        purpose: "Test hashed-key membership in fixed memory with no false negatives.",
        assumption: "The caller supplies stable hashes; the standard default hasher is not stable across runs.",
        example: "Skip disk reads for keys a segment cannot contain.",
        requires: &[],
        aliases: &["bloom filter", "membership filter", "probabilistic set"],
    }
    "storage.free_space_map@0.1.0" => "free_space_map.rs" {
        binding: stringify!(use app_components::free_space_map::FreeSpaceMap;),
        interface: "FreeSpaceMap::new(total_bytes), allocate(size) -> Option<u64>, free(offset, size) -> Result<(), FreeError>, free_bytes(), fragmentation_bp()",
        name: "Free space extent map",
        purpose: "Allocate best-fit extents and coalesce freed space, rejecting double frees.",
        assumption: "Frees must match live allocations by the caller's bookkeeping; overlaps are rejected.",
        example: "Manage space inside a single data file.",
        requires: &[],
        aliases: &["free space map", "extent allocator", "best fit allocation"],
    }
}

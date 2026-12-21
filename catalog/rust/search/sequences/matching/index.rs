modules! {
    "search.kmp_match_positions@0.1.0" => "kmp_match_positions.rs" {
        binding: stringify!(use app_components::kmp_match_positions::kmp_match_positions;),
        interface: "kmp_match_positions<T: Eq>(haystack: &[T], pattern: &[T]) -> Option<Vec<usize>>",
        name: "KMP match positions",
        purpose: "Locate every occurrence of a nonempty contiguous pattern, including overlapping matches.",
        assumption: "Positions are zero-based element offsets; empty patterns are rejected.",
        example: "kmp_match_positions(&haystack, &pattern)",
        requires: &["data.prefix_function@0.1.0"],
        aliases: &["kmp match positions", "knuth morris pratt"],
    }
    "search.longest_common_contiguous_match@0.1.0" => "longest_common_contiguous_match.rs" {
        binding: stringify!(use app_components::longest_common_contiguous_match::longest_common_contiguous_match;),
        interface: "longest_common_contiguous_match<T: Eq>(left: &[T], right: &[T], max_cells: usize) -> Option<(std::ops::Range<usize>, std::ops::Range<usize>)>",
        name: "Longest common contiguous match",
        purpose: "Find the longest contiguous matching segment shared by two sequences.",
        assumption: "Cell budget bounds all pair comparisons; ties favor the earliest ending left segment, then earliest ending right segment.",
        example: "longest_common_contiguous_match(&left, &right, max_cells)",
        requires: &[],
        aliases: &["longest common contiguous match"],
    }
    "search.byte_suffix_array@0.1.0" => "byte_suffix_array.rs" {
        binding: stringify!(use app_components::byte_suffix_array::byte_suffix_array;),
        interface: "byte_suffix_array(bytes: &[u8], max_bytes: usize) -> Option<Vec<usize>>",
        name: "Byte suffix array",
        purpose: "Sort all nonempty byte suffixes lexicographically and return their starting offsets.",
        assumption: "Caller supplies a total input byte budget; byte offsets need not be UTF-8 scalar boundaries.",
        example: "byte_suffix_array(&bytes, max_bytes)",
        requires: &[],
        aliases: &["byte suffix array"],
    }
    "search.suffix_array_matches@0.1.0" => "suffix_array_matches.rs" {
        binding: stringify!(use app_components::suffix_array_matches::suffix_array_matches;),
        interface: "suffix_array_matches(bytes: &[u8], suffixes: &[usize], pattern: &[u8]) -> Option<Vec<usize>>",
        name: "Suffix array matches",
        purpose: "Locate a nonempty exact byte pattern with a validated precomputed suffix array.",
        assumption: "Array must contain each starting byte exactly once and be lexicographically sorted; positions are returned in ascending original order.",
        example: "suffix_array_matches(&bytes, &suffixes, &pattern)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["suffix array matches"],
    }
    "search.longest_repeated_byte_substring@0.1.0" => "longest_repeated_byte_substring.rs" {
        binding: stringify!(use app_components::longest_repeated_byte_substring::longest_repeated_byte_substring;),
        interface: "longest_repeated_byte_substring(bytes: &[u8], max_bytes: usize) -> Option<std::ops::Range<usize>>",
        name: "Longest repeated byte substring",
        purpose: "Find a longest repeated byte substring by comparing neighboring sorted suffixes.",
        assumption: "Overlapping occurrences are allowed; earliest original start wins equal lengths; no repeated substring yields an empty range.",
        example: "longest_repeated_byte_substring(&bytes, max_bytes)",
        requires: &["search.byte_suffix_array@0.1.0"],
        aliases: &["longest repeated byte substring"],
    }
    "search.wildcard_scalar_match@0.1.0" => "wildcard_scalar_match.rs" {
        binding: stringify!(use app_components::wildcard_scalar_match::wildcard_scalar_match;),
        interface: "wildcard_scalar_match(pattern: &str, text: &str, max_cells: usize) -> Option<bool>",
        name: "Wildcard scalar match",
        purpose: "Match an entire string against a simple wildcard pattern with star and question-mark semantics.",
        assumption: "Star matches zero or more Unicode scalars, question mark exactly one scalar, and all other characters literally; caller bounds DP cells.",
        example: "wildcard_scalar_match(&pattern, &text, max_cells)",
        requires: &[],
        aliases: &["wildcard scalar match"],
    }
    "search.multi_pattern_byte_search@0.1.0" => "multi_pattern_byte_search.rs" {
        binding: stringify!(use app_components::multi_pattern_byte_search::MultiPatternByteSearch;),
        interface: "MultiPatternByteSearch::new(patterns,max_nodes,max_output_refs)->Option<Self>, matches(bytes,max_matches)->Option<Vec<(usize,usize)>>",
        name: "Multi pattern byte search",
        purpose: "Index multiple nonempty byte patterns in a trie with failure links and locate all occurrences.",
        assumption: "Patterns are identified by input position; overlapping and repeated patterns retain identity; results are ordered by match ending position then pattern index.",
        example: "MultiPatternByteSearch::new(patterns, max_nodes, max_output_refs)",
        requires: &[],
        aliases: &["multi pattern byte search"],
    }
}

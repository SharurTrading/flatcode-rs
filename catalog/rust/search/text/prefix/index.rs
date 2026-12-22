modules! {
    "data.prefix_range@0.1.0" => "prefix_range.rs" {
        binding: stringify!(use app_components::prefix_range::prefix_range;),
        interface: "prefix_range<S: AsRef<str>>(items: &[S], prefix: &str) -> Result<Range<usize>, UnsortedInput>",
        name: "Sorted prefix lookup",
        purpose: "Find the contiguous range of strings that begin with a prefix.",
        assumption: "Sorted strings in the same case-sensitive order as the lookup.",
        example: "Find names starting with the typed letters.",
        requires: &[],
        aliases: &[
            "autocomplete",
            "prefix search",
            "starts with",
            "typeahead",
            "sorted text",
        ],
    }
    "search.prefix_trie@0.1.0" => "prefix_trie.rs" {
        binding: stringify!(use app_components::prefix_trie::PrefixTrie;),
        interface: "PrefixTrie<V>::default() · insert(key: &str, value: V), get(key), remove(key), longest_prefix(text) -> Option<(&str, &V)>, complete(prefix, limit) -> Vec<(String, &V)>",
        name: "Mutable UTF-8 prefix trie",
        purpose: "Maintain an updatable character trie with bounded prefix completion and longest-prefix lookup.",
        assumption: "Exact Unicode scalar matching. Empty keys are supported. Removal prunes empty branches.",
        example: "trie.complete(\"billing/\", 10)",
        requires: &[],
        aliases: &["trie", "mutable autocomplete", "longest prefix match", "prefix dictionary"],
    }
}

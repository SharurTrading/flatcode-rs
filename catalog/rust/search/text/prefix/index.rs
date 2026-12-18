modules! {
    "data.prefix_range@0.1.0" => "prefix_range.rs" {
        binding: stringify!(use app_components::prefix_range::prefix_range;),
        interface: "prefix_range(items, prefix)",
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
}

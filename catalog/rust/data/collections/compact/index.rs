modules! {
    "data.bounded_bit_set@0.1.0" => "bounded_bit_set.rs" {
        binding: stringify!(use app_components::bounded_bit_set::BoundedBitSet;),
        interface: "BoundedBitSet::new(universe)->Option<Self>, insert(index)->Option<bool>, remove(index)->Option<bool>, contains(index)->Option<bool>, cardinality()->usize, indexes()->impl Iterator<Item=usize>",
        name: "Bounded bit set",
        purpose: "Represent exact membership in a bounded zero-based integer universe using packed machine words.",
        assumption: "Out-of-range indexes return None; membership changes report whether the set changed.",
        example: "BoundedBitSet::new(universe)",
        requires: &[],
        aliases: &["bounded bit set"],
    }
    "data.probabilistic_membership_bits@0.1.0" => "probabilistic_membership_bits.rs" {
        binding: stringify!(use app_components::probabilistic_membership_bits::ProbabilisticMembershipBits;),
        interface: "ProbabilisticMembershipBits::new(bits,hash_count)->Option<Self>, insert(positions:&[usize])->bool, possibly_contains(positions:&[usize])->Option<bool>",
        name: "Probabilistic membership bits",
        purpose: "Maintain an approximate membership filter from caller-supplied stable hash positions.",
        assumption: "Every key must use the same configured positive number of positions inside the bit universe; insertions never clear bits. Positive matches can be false positives.",
        example: "ProbabilisticMembershipBits::new(bits, hash_count)",
        requires: &["data.bounded_bit_set@0.1.0"],
        aliases: &["probabilistic membership bits"],
    }
    "data.count_min_counters@0.1.0" => "count_min_counters.rs" {
        binding: stringify!(use app_components::count_min_counters::CountMinCounters;),
        interface: "CountMinCounters::new(width,depth,max_cells)->Option<Self>, add(positions,amount)->bool, estimate(positions)->Option<u64>",
        name: "Count min counters",
        purpose: "Track approximate positive occurrence counts using multiple caller-supplied stable hash positions.",
        assumption: "Every key uses one column position per row; collisions can overestimate counts; insertion never decreases counts.",
        example: "CountMinCounters::new(width, depth, max_cells)",
        requires: &[],
        aliases: &["count min counters"],
    }
}

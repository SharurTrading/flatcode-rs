modules! {
    "backend.bounded_owned_vec@0.1.0" => "bounded_owned_vec.rs" {
        binding: stringify!(use app_components::bounded_owned_vec::BoundedOwnedVec;),
        interface: "BoundedOwnedVec<T>::new(limit), try_push(item), try_extend(Vec<T>), as_slice(), as_mut_slice(), pop()",
        name: "Bounded owned vec",
        purpose: "Maintain an owned vector with a fixed logical item limit and recoverable batch admission.",
        assumption: "Limit counts elements including zero-sized values; a failed mutation returns all submitted values without partial insertion.",
        example: "BoundedOwnedVec::new(limit)",
        requires: &[],
        aliases: &["bounded owned vec"],
    }
    "backend.bounded_map@0.1.0" => "bounded_map.rs" {
        binding: stringify!(use app_components::bounded_map::BoundedMap;),
        interface: "BoundedMap::new(capacity), insert(key, value) -> (Option<V>, Option<(K, V)>), get(&key), remove(&key)",
        name: "Bounded FIFO map",
        purpose: "Cap map size by evicting the oldest inserted key, returning every eviction.",
        assumption: "Replacement keeps the original insertion order; this is FIFO eviction, not LRU.",
        example: "Hold the most recent thousand session entries without growth.",
        requires: &[],
        aliases: &["bounded map", "fifo map", "capped map"],
    }
    "backend.bounded_stack@0.1.0" => "bounded_stack.rs" {
        binding: stringify!(use app_components::bounded_stack::BoundedStack;),
        interface: "BoundedStack::new(capacity), push(item) -> Result<(), StackFull<T>>, pop(), peek(), peek_mut()",
        name: "Bounded stack",
        purpose: "A LIFO stack that returns items it cannot hold instead of growing without bound.",
        assumption: "Capacity counts items. A rejected push changes nothing.",
        example: "Bound a parser or undo stack explicitly.",
        requires: &[],
        aliases: &["bounded stack", "capped stack", "lifo limit"],
    }
}

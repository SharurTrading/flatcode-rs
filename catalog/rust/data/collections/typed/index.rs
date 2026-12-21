modules! {
    "data.typed_index_vec@0.1.0" => "typed_index_vec.rs" {
        binding: stringify!(use app_components::typed_index_vec::TypedIndexVec;),
        interface: "TypedIndexVec<Tag,T>::default(), try_insert(value)->Result<TypedIndex<Tag>,InsertError<T>>, get(index), get_mut(index), iter(), len(), is_empty()",
        name: "Typed index vec",
        purpose: "Store append-only values behind typed integer indexes that distinguish unrelated index domains at compile time.",
        assumption: "Tag identifies an index domain rather than a particular vector instance; indexes remain stable because removal is unavailable.",
        example: "TypedIndexVec::default()",
        requires: &[],
        aliases: &["typed index vec", "typed handles"],
    }
}

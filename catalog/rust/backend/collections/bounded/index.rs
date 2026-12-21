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
}

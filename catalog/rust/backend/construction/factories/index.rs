modules! {
    "backend.factory_registry@0.1.0" => "factory_registry.rs" {
        binding: stringify!(use app_components::factory_registry::FactoryRegistry;),
        interface: "FactoryRegistry<'a,K: Ord,C,P,E>::new(), register<F: Fn(&C) -> Result<P,E> + 'a>(K, F) -> Result<(), DuplicateFactory<K,F>>, contains_key(&K) -> bool, create(&K, &C) -> Result<P,ConstructionError<E>>",
        name: "Typed registry of runtime-selected factories",
        purpose: "Register heterogeneous constructors under unique keys, reject duplicate registrations with their inputs, and construct a product with distinct unknown-key and constructor failure errors.",
        assumption: "Keep key ordering stable. A duplicate returns the rejected key and factory. The caller supplies constructors and owns their effects.",
        example: "Register pluggable exporters by format and instantiate the chosen exporter from its configuration.",
        requires: &[],
        aliases: &["factory", "factory method", "dynamic constructors", "constructor registry", "plugin registration", "runtime factory selection"],
    }
    "backend.factory_batch@0.1.0" => "factory_batch.rs" {
        binding: stringify!(use app_components::factory_batch::factory_batch;),
        interface: "factory_batch(&factory_registry::FactoryRegistry<'_,K,C,P,E>, requests: &[(K,C)]) -> Result<Vec<P>,BatchConstructionError<E>>",
        name: "Build a batch from registered factories",
        purpose: "Verify every requested key before running constructors, build in request order including repeats, and report the first missing key or construction failure with its request index. Return products only on full success.",
        assumption: "Keep key ordering stable. Check all keys first, then build in order. Errors identify the zero-based request. Earlier side effects can persist.",
        example: "Validate the exporter types in a deployment list before creating any configured exporters.",
        requires: &["backend.factory_registry@0.1.0"],
        aliases: &["batch factory", "constructor preflight", "validate all factory keys", "ordered bulk construction"],
    }
    "backend.build_validated@0.1.0" => "build_validated.rs" {
        binding: stringify!(use app_components::build_validated::build_validated;),
        interface: "build_validated(create, validate) -> Result<T, BuildValidatedError<T, E, V>>",
        name: "Build then validate",
        purpose: "Create a value and validate it, returning the built value itself when validation fails.",
        assumption: "Validation runs only after successful creation. The invalid value comes back for inspection or repair.",
        example: "Build a configuration and reject it with the offending value in hand.",
        requires: &[],
        aliases: &["build validated", "validating factory", "create and check"],
    }
}

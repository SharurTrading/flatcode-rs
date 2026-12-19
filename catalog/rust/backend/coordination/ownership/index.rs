modules! {
    "backend.reusable_pool@0.1.0" => "reusable_pool.rs" {
        binding: stringify!(use app_components::reusable_pool::ReusablePool;),
        interface: "ReusablePool<T>::new(impl IntoIterator<Item=T>), capacity(&self) -> usize, available(&self) -> usize, try_acquire(&self) -> Option<RefMut<'_,T>>",
        name: "Fixed reusable object pool with scoped leases",
        purpose: "Lease distinct owned objects for exclusive use in initial slot order without waiting, reject acquisition when all slots are borrowed and restore capacity on guard drop.",
        assumption: "Single-threaded pool, finite fixed set of caller-provided objects. Mutations persist between leases, so callers own any reset needed for reuse. Forgetting a lease permanently borrows its slot.",
        example: "Lease independent scratch formatting buffers from a bounded set until each formatting operation completes.",
        requires: &[],
        aliases: &["object pool", "reusable buffer pool", "scratch resource pool", "RAII lease", "exclusive resource checkout", "scoped object borrowing"],
    }
    "backend.scoped_override@0.1.0" => "scoped_override.rs" {
        binding: stringify!(use app_components::scoped_override::ScopedOverride;),
        interface: "ScopedOverride<'a,T: Copy>::new(&'a mut T,T), Deref<Target=T>, DerefMut, Drop",
        name: "Scoped temporary setting override",
        purpose: "Temporarily replace an in-memory copyable setting through an exclusive guard, then restore the saved setting on drop, including nested scopes and early errors.",
        assumption: "Exclusive in-memory access to a Copy setting. Hold the guard throughout the override. Forgetting the guard or terminating without unwinding skips restoration.",
        example: "Temporarily switch a formatter to a more detailed output mode for one operation and restore the surrounding mode.",
        requires: &[],
        aliases: &["RAII setting guard", "temporarily replace", "restore on drop", "scoped configuration override", "nested temporary state"],
    }
}

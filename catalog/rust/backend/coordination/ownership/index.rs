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
    "backend.scoped_capacity_permits@0.1.0" => "scoped_capacity_permits.rs" {
        binding: stringify!(use app_components::scoped_capacity_permits::ScopedCapacity;),
        interface: "ScopedCapacity::new(limit), try_acquire(NonZeroUsize)->Result<ScopedPermit<'_>,CapacityExceeded>, available()",
        name: "Scoped capacity permits",
        purpose: "Reserve capacity in a single-threaded owner through scoped non-cloneable permits.",
        assumption: "Successful permits hold capacity until normal scope exit; leaked permits retain capacity; no threading, blocking or durability guarantee.",
        example: "ScopedCapacity::new(limit)",
        requires: &[],
        aliases: &["scoped capacity permits"],
    }
    "backend.front_item_lease@0.1.0" => "front_item_lease.rs" {
        binding: stringify!(use app_components::front_item_lease::FrontItemLease;),
        interface: "FrontItemLease<'a,T>::acquire(&'a mut VecDeque<T>)->Option<Self>, get(), get_mut(), commit()->Option<T>, Drop",
        name: "Front item lease",
        purpose: "Lease the front owned queue item and return it to its original position on normal scope exit unless committed.",
        assumption: "Guard exclusively borrows the queue for its lifetime; mutations to leased value persist if it is requeued; forgetting guard leaks its item.",
        example: "FrontItemLease::acquire(&mut queue)",
        requires: &[],
        aliases: &["front item lease", "queue lease", "rollback on drop"],
    }
    "backend.with_explicit_cleanup@0.1.0" => "with_explicit_cleanup.rs" {
        binding: stringify!(use app_components::with_explicit_cleanup::with_explicit_cleanup;),
        interface: "with_explicit_cleanup(resource,operation:FnOnce(&mut R)->Result<T,E>,cleanup:FnOnce(R)->Result<(),(R,C)>)->Result<T,CleanupFailure<T,R,E,C>>",
        name: "With explicit cleanup",
        purpose: "Run a fallible operation followed by explicit fallible cleanup while preserving both outcomes and recoverable resource ownership.",
        assumption: "Cleanup runs after every ordinary operation return. Cleanup must return the resource on failure; no claim is made for panic, process termination or durability.",
        example: "with_explicit_cleanup(resource, operation, cleanup)",
        requires: &[],
        aliases: &["with explicit cleanup"],
    }
    "backend.rollback_guard@0.1.0" => "rollback_guard.rs" {
        binding: stringify!(use app_components::rollback_guard::RollbackGuard;),
        interface: "RollbackGuard::new(value, rollback), value(), value_mut(), commit() -> T, rollback_now()",
        name: "Rollback on drop guard",
        purpose: "Run a rollback closure with the guarded value unless the guard is committed first.",
        assumption: "Rollback must not panic; panicking during unwind aborts. Commit or rollback_now each run at most once.",
        example: "Undo a half-written registration unless it completes.",
        requires: &[],
        aliases: &["rollback guard", "undo on drop", "scope rollback"],
    }
}

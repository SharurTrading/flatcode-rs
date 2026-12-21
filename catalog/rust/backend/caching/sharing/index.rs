modules! {
    "backend.weak_interner@0.1.0" => "weak_interner.rs" {
        binding: stringify!(use app_components::weak_interner::WeakInterner;),
        interface: "WeakInterner<K: Ord,V>::new(), get(&self,&K) -> Option<Rc<V>>, intern(&mut self,K,impl FnOnce(&K) -> Result<V,E>) -> Result<Rc<V>,InternError<K,E>>, prune(&mut self) -> usize",
        name: "Weak interning of live shared objects",
        purpose: "Share one live allocation per equivalent key, construct missing or expired values on demand, preserve the key on construction failure and explicitly prune dead entries.",
        assumption: "Single-threaded Rc ownership. Equal keys identify equivalent values and ordering stays stable. Strong handles held by callers determine value lifetimes. The caller controls pruning, key count and interior mutability.",
        example: "Share compiled display patterns while any view uses them, allowing values to disappear when the last view closes.",
        requires: &[],
        aliases: &["flyweight", "weak cache", "weak interning", "canonical shared allocation", "deduplicate live objects", "weak reference pool"],
    }
    "backend.projection_memo@0.1.0" => "projection_memo.rs" {
        binding: stringify!(use app_components::projection_memo::ProjectionMemo;),
        interface: "ProjectionMemo<S: ?Sized,T>::new(), get(&mut self,&Rc<S>,impl FnOnce(&S) -> Result<T,E>) -> Result<Rc<T>,E>, clear(&mut self) -> Option<Rc<T>>",
        name: "Memoize a derivation by shared snapshot identity",
        purpose: "Reuse a derived artifact for the same source allocation, recalculate on identity change, preserve the previous entry on projection failure and return independent artifact handles.",
        assumption: "Single-threaded Rc ownership, one cache entry. Sources remain logically immutable while their allocation identity is unchanged. Clear the memo when projection semantics change. Projection effects belong to caller.",
        example: "Reuse a derived report summary while views share the same immutable source snapshot, rebuilding it when the source is replaced.",
        requires: &[],
        aliases: &["memoized projection", "derived snapshot cache", "identity memoization", "weak snapshot reference", "shared computed artifact", "immutable snapshot cache"],
    }
    "backend.concurrent_memo_insert@0.1.0" => "concurrent_memo_insert.rs" {
        binding: stringify!(use app_components::concurrent_memo_insert::ConcurrentMemo;),
        interface: "ConcurrentMemo<K,V>::new(limit), get(&K)->Result<Option<Arc<V>>,MemoPoisoned>, get_or_compute(key,build)->Result<Arc<V>,MemoError<K,V,E>>",
        name: "Concurrent memo insert",
        purpose: "Publish an immutable memoized value after computing outside a shared lock and rechecking for concurrent insertion.",
        assumption: "Keys must retain stable ordering and cached values must remain logically immutable. Computations may run more than once for the same missing key and must tolerate discarded successful results.",
        example: "ConcurrentMemo::new(limit)",
        requires: &[],
        aliases: &["concurrent memo insert"],
    }
}

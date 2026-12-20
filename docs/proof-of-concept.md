# One blueprint, two revisions of a Rust project

**The compiler generated and updated a working dispatch project.** We verified the wiring, the update boundary and an application rule. Whether smaller models produce more maintainable code this way remains unmeasured.

## What the architect supplied

The [dispatch blueprint](../examples/blueprints/dispatch.toml) describes a work order, a queue factory, three services and one workflow. The workflow reads one snapshot from an order book. Search and scheduling share the selection of current orders.

```toml
[services.dispatch_waves]
pattern = "schedule"
from = "current_orders"
requires = "prerequisites"
policy = "ready_for_dispatch"
```

Flatcode supplies the records, port, in-memory adapter, implementations, recursive helpers and tests. The application decides whether a cancelled order can be dispatched.

```rust
pub fn ready_for_dispatch(order: &WorkOrder) -> bool {
    !order.cancelled
}
```

## What the tests established

| Exercise | Observed result |
| --- | --- |
| First generation | The dispatch scaffold passed 57 local tests, including inherited and generated checks. |
| Business handoff | An independent application test found the latest title, excluded stale text, kept a cancelled order searchable and reported the blocked work that depended on it. |
| Capacity change | Changing 32 to 2 preserved the local policy, entry point and application tests. The queue rejected the third item. |
| Identical apply | The test compared every file's contents and modification time. All stayed unchanged. |
| Conflict | An edit to a managed test blocked an update. The project remained unchanged. |
| Removal | Switching the [receiving design](../examples/blueprints/receiving.toml) to a single selector removed the unused consensus code and benchmark while retaining the shared selector and an unrelated file. |

The [acceptance tests](../tests/blueprint.rs) exercise the CLI and the generated application separately. In a separate runnable demo, both generated benchmarks ran over 128 records for 16 iterations each. These are smoke measurements. We made no runtime budget or formal proof claim.

## What would justify continuing

Compare one unseen business request with a second hidden change across plain Luna, Luna using a blueprint and a frontier implementation. Count the architect's work. Hold the application checks and individual faults fixed. Review the complete code with the method labels hidden, including vocabulary, rule placement, tests and maintenance changes. Require a clear improvement over plain Luna and performance close to the frontier implementation before expanding the catalog. Compare cost only after quality.

The [single-file pilot](https://github.com/SharurTrading/flatcode-rs/blob/76e8cf7ac68e64d542200b026bbfcf1bc91456e5/docs/proof-of-concept.md) missed its targets. The [file library trial](https://github.com/SharurTrading/flatcode-rs/blob/17a4f08f10c63e66cad9f09992a201e7e9790e87/docs/proof-of-concept.md) caught one more kind of fault but tied plain Luna on maintainability. Neither trial used this compiler.

# Rust development catalog

> Choose a reusable behavior, inspect its assumptions and take its tests with it.

These are the unpublished modules built into Flatcode. Open a folder’s `index.rs` for the contracts, search terms and pinned dependencies. Each adjacent Rust file contains its implementation and local tests.

| Looking for | Start here |
| --- | --- |
| Backend | [Queues](backend/buffering/queues/), [caches](backend/caching/eviction/), [factories](backend/construction/factories/), [limits](backend/control/limits/), [retries](backend/control/retries/), [state updates](backend/state/updates/), [timers](backend/time/events/) |
| Construction | [Staged builders](backend/construction/builders/), [initialization](backend/construction/initialization/), [resource leases](backend/coordination/ownership/), [shared objects](backend/caching/sharing/) |
| Request handling | [Handler chains](backend/delivery/handlers/), [strategies](backend/control/strategies/), [messages](backend/delivery/messaging/), [typed dispatch](backend/coordination/mediation/) |
| Services | [Workers](runtime/service/workers/), [background work](runtime/background/latest/), [scheduling](backend/scheduling/), [coordination](backend/coordination/), [delivery](backend/delivery/) |
| Rust idioms | [Validated collections](data/collections/validated/), [recoverable iterators](data/iterators/validated/), [thread queues, shutdown, initialization and semaphores](backend/threads/coordination/), [test doubles](data/testing/) |
| Streams | [Bounded reads](storage/io/reading/), [stream relays](storage/io/copying/), [partial and vectored writes](storage/io/writing/), [framing](storage/streams/framing/), [binary formats](data/binary/) |
| Layout and media | [Viewport](data/layout/viewport/), [geometry](data/geometry/), [raster](data/media/raster/), [audio](data/media/audio/) |
| Storage | [Journal](storage/journal/), [snapshots](storage/records/snapshots/), [events](storage/events/), [synchronization](storage/sync/) |
| Data processing | [Import](data/import/), [export](data/export/), [validation](data/validation/), [graphs](data/graphs/), [measurements](data/measurements/) |
| Optimization | [Weighted routes](data/graphs/routing/), [spanning trees and clustering](data/graphs/spanning/), [budgeted selection](data/optimization/selection/), [sequence comparison](data/optimization/sequences/), [matrix planning](data/optimization/planning/) |
| Time ranges | [Coverage](data/intervals/coverage/), [availability](data/intervals/availability/) |
| Records | [Editing](data/records/editing/), [revisions](data/records/revisions/), [ranking](data/ranking/selection/), [pagination](data/ranking/pages/) |
| Collections | [Grouping](data/collections/grouping/), [sorted inputs](data/collections/sorted/), [windows](data/windows/partitioning/), [rolling totals](data/windows/aggregation/) |
| Search | [Indexed records](search/records/indexing/), [sorted slices](search/sorted_slice/bounds/), [text prefixes](search/text/prefix/), [indexing](search/text/indexing/), [excerpts](search/text/excerpts/) |
| Desktop | [Workbench](ui/egui/workspace/), [chrome](ui/egui/chrome/), [navigation](ui/egui/navigation/), [forms](ui/egui/forms/), [tables](ui/egui/tables/), [visuals](ui/egui/visuals/), [overlays](ui/egui/overlays/) |
| egui | [Filters](ui/egui/filters/), [results](ui/egui/results/), [feedback](ui/egui/feedback/) |

## Plan the next batch

Start with one task an application needs. In the [Rust MVP issue](https://github.com/SharurTrading/flatcode-rs/issues/4), list the missing behaviors in priority order. For each, name a caller, the engineering pattern, the closest existing module and one failure the new code must prevent. Skip a proposal if the existing module already covers it.

| Priority | Start with | What would justify another snippet? |
| --- | --- | --- |
| 1 | Ownership, fallible iteration and typed state | A failed operation loses a value, repeats a side effect or confuses missing data with invalid input. |
| 2 | Bounded I/O and service handoffs | A short write, full queue or disconnected consumer loses progress. |
| 3 | Repeated wiring in backend and egui projects | Two projects need the same composition and independent tests can check the boundary. |

For example, pair [PendingWrite](storage/io/writing/pending_write.rs) with a [scripted writer](data/testing/io/scripted_writer.rs). The [integration test](../../tests/scenarios/round_trips.rs) makes a printer pause after two bytes, retries the write and checks that every byte arrives exactly once. That case needed a test and no new component.

1. **Select a theme.** Start with 20–50 related candidates or fewer for complex work. Split ownership by folder. Give each author the same pinned dependencies and keep independent acceptance cases separate.
2. **Review behavior.** Check names, ownership, limits, ties and failure paths. Compare broad input spaces with a simple reference. Use the [risk criteria](../../docs/design/snippets.md#how-much-validation-is-enough) to decide when benchmarks or proofs add evidence.
3. **Test both delivery paths.** Export each candidate alone with `flatcode get`. Generate a blueprint with the batch in `components` and check imports, dependencies and regeneration. Run `./check` before pushing.
4. **Close the batch.** Record what was integrated, combined or rejected against the issue. Use the next real application change to prioritize gaps. Track [registry publication](../../docs/design/snippets.md#registry-publication) separately.

## Check properties across components

From the repo root, run `./check properties` for [Bolero checks](../../validation/lib.rs) against the actual catalog files. Use `./check kani` for the [symbolic subset](../../validation/symbolic.rs) after [installing Kani](https://model-checking.github.io/kani/install-guide.html). These are optional maintainer checks in a separate Cargo workspace. Neither tool is a dependency of generated applications.

Compare against a simpler calculation or a second representation. Generate exact ties, cutoffs and overflows deliberately. Check both the successful answer and when rejection is allowed. Record the domain of each proof, including fixed dimensions or smaller input types. See the [pilot results](../../docs/design/evaluation.md#catalog-property-checks).

## Write a component

Use Rust directly when a standard operation already fits. For example, use `Iterator::partition` to split a list. Reach for a component when the order of operations, failure handling or interaction deserves its own tests. [Current records](data/records/revisions/current_records.rs) resolve revisions before filtering so a deleted record cannot reappear.

Keep inputs, outputs and policy in the caller. A module exposes the smallest useful operation and its assumptions. Use caller-defined ticks for clock arithmetic. Specify a fixed unit when the implementation converts values or calls an API that requires it. Supply a usable import so the caller can name the operation with Rust’s `as` syntax.

To add a module, put the file and its entry together, include it in the [test crate](../../tests/components.rs) and add any new folder to the [folder index](index.rs). Follow the [validation criteria](../../docs/design/snippets.md#how-much-validation-is-enough) before proposing a [registry package](../../docs/design/snippets.md#package-layout).

Write each test so a reader can tell what broke from its name. In the [bounded queue](backend/buffering/queues/bounded_queue.rs), `rejects_zero_capacity` stands alone. Rejection and retry belong together because the second step checks ownership of the returned item. Use concrete values, name them in the caller’s terms and make the expected result easy to see. Split unrelated outcomes. Review the assertions alongside the names.

When callers repeatedly get an integration detail wrong, show it once in a short module-level Rust example, as in [mixed sort directions](data/records/resolution/latest_ranked_slice.rs). Start the first `rust` block in the opening `//!` docs with the catalog import. Show all setup and assert an observable result. Flatcode uses the example in single-match guidance and requires its doctest to pass. Keep business policy in the caller.

Put `#[test]` or `#[tokio::test]` functions directly in `#[cfg(test)] mod tests`. The build indexes these names and rejects missing tests, ignored cases and placeholders such as `contract` or `test_1`. Verification requires every indexed case to pass. Run `flatcode-dev verify backend.bounded_queue` to see the behaviors a caller will read.

## Search in an existing Rust project

Blueprint search borrows a snapshot. If your application needs to update records in place, add `"search.record_index@0.1.0"` to the blueprint’s top-level `components` list. Pin any helpers you import directly before regenerating.

For a standalone mutable directory, run this in a new Rust binary project.

```sh
flatcode get "fast search" --out src/customers.rs
```

Use the generated module in `src/main.rs`.

```rust
mod customers;

use customers::RecordIndex as CustomerDirectory;
use std::num::NonZeroUsize;

fn main() {
    let mut directory = CustomerDirectory::default();
    directory.replace(42, "Ada Brooks", "Ada Brooks London");

    let (total, ids) = directory.page("London", 0, NonZeroUsize::MIN);
    assert_eq!(total, 1);
    assert_eq!(ids, [42]);

    assert_eq!(directory.remove(42), Some("Ada Brooks"));
}
```

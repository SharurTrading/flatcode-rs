# Rust development catalog

These are the unpublished modules built into Flatcode. Open a folder’s `index.rs` for the contracts, search terms and pinned dependencies. Each adjacent Rust file contains its implementation and local tests.

| Looking for | Start here |
| --- | --- |
| Backend | [Queues](backend/buffering/queues/), [caches](backend/caching/eviction/), [limits](backend/control/limits/), [retries](backend/control/retries/), [state updates](backend/state/updates/), [timers](backend/time/events/) |
| Time ranges | [Coverage](data/intervals/coverage/), [availability](data/intervals/availability/) |
| Records | [Revisions](data/records/revisions/), [ranking](data/ranking/selection/), [pagination](data/ranking/pages/) |
| Collections | [Grouping](data/collections/grouping/), [sorted inputs](data/collections/sorted/), [windows](data/windows/partitioning/), [rolling totals](data/windows/aggregation/) |
| Search | [Sorted slices](search/sorted_slice/bounds/), [text prefixes](search/text/prefix/) |
| egui | [Filters](ui/egui/filters/), [results](ui/egui/results/), [feedback](ui/egui/feedback/) |

Use Rust directly when a standard operation already fits. For example, use `Iterator::partition` to split a list. Reach for a component when the order of operations, failure handling or interaction deserves its own tests. [Current records](data/records/revisions/current_records.rs) resolve revisions before filtering so a deleted record cannot reappear.

To add a module, put the file and its entry together, include it in the [test crate](../../tests/components.rs) and add any new folder to the [folder index](index.rs). Follow the [validation criteria](../../docs/design/snippets.md#how-much-validation-is-enough) before proposing a [registry package](../../registry/rust/README.md).

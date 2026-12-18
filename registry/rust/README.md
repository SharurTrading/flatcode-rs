# Rust snippets

> Give each Rust package one home and let the catalog offer many ways to find it.

No packages are published yet. Begin with [one job list binding](../../docs/scope.md#first-working-change). Add directories when a real package needs them.

## Where a package lives

Start with the capability. Narrow by framework, data shape or technique where that helps a reader choose. Use lowercase names with underscores. The final directory contains the [package manifest](../../docs/design/snippets.md#package-layout). These are illustrative paths relative to `registry/rust/`.

```text
numeric/floor_div/
search/sorted_slice/binary_search/
search/text/prefix/trie_lookup/
ui/egui/inputs/date_picker/
ui/egui/tables/virtual_rows/
concurrency/channels/bounded/try_send/
architecture/backend/workers/supervised_pool/
architecture/desktop/egui/background_jobs/
```

Keep shared components in their own area. The desktop and backend architectures both reference the same channel package. Give each package its own directory tree. Never put one package inside another.

Use ordinary `.rs` files for Rust implementations and tests. A reader can open `implementation/floor_div.rs` and `validation/internal/quotient_bounds.rs` directly. Keep bindings, contracts and evidence alongside the code. Add slots and benchmarks [when needed](../../docs/design/snippets.md#how-much-validation-is-enough).

## Keeping paths stable

- Use the package's stable ID in compositions. The [batch manifest](../batches/README.md) lists the physical path at submission. A directory name never determines identity.
- Put alternate names, use cases and search terms in the [catalog](../../docs/design/snippets.md#discovery-and-compatibility). A table can appear under both “egui” and “large lists” without a second copy.
- Keep versions in immutable releases. A move updates the current lookup for the same ID. Preserve old [pins](../../docs/design/provenance.md#snippet-provenance-and-the-lockfile), revisions and digests. Check that both old and new lookups resolve before accepting a move.

## What it does not own

- The generic package model or registry policy: [domain/snippets](../../src/domain/snippets/README.md)
- Language indexing, editing or verifier execution: [Rust language adapter](../../src/adapters/languages/rust/README.md) and [Rust verifiers](../../src/adapters/verifiers/rust/README.md)
- Benchmark and measurement execution: [Rust performance adapters](../../src/adapters/performance/rust/README.md)

## Related documents

- [Snippet registry](../README.md)
- [Documentation and comments](../../docs/design/documentation.md)
- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

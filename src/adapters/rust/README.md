# Rust

> The Rust language boundary: indexing, symbol extraction and deterministic AST edits.

The `rust` subarea is the Rust language boundary of the adapter layer. It keeps Rust-specific syntax, AST types and tooling out of the inner layers.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Semantic indexing through rust-analyzer, compiler data and syntax parsing
- Symbol extraction for [domain/symbols](../../domain/symbols/README.md)
- Deterministic AST-backed edits for [application/editing](../../application/editing/README.md): insert, replace, rename, imports and formatting
- Rust-specific syntax and AST types

## What it does not own

- Architecture policy
- Snippet choice
- Validator authoring
- Whether a change is correct

These remain in the inner layers: [domain](../../domain/README.md) and [application](../../application/README.md).

## Related documents

- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 1 (`STYLE-IDIOMS`) and Law 3 (`LAW-LAYERS`)
- [Rust idioms and patterns review guide](../../../docs/rust-idioms-and-patterns-review.md)

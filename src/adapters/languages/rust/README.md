# Rust language adapter

> The Rust language boundary for source indexing, symbol extraction and deterministic AST edits.

The `rust` language adapter keeps Rust syntax, AST types and source transformations out of the language-neutral core.

The [page renderer](pages.rs) supports one fixture and validates its names. Editing existing source through an AST remains planned.

## What it owns

- Semantic indexing through rust-analyzer, compiler data and syntax parsing
- Symbol extraction for [domain/symbols](../../../domain/symbols/README.md)
- Deterministic AST-backed edits for [application/editing](../../../application/editing/README.md): insert, replace, rename, imports and formatting
- Rustdoc rendering, comment attachment and preservation, and stable-ID marker emission
- Rust-specific syntax and AST types

## What it does not own

- Verification tool adapters live in [Rust verifiers](../../verifiers/rust/README.md).
- Snippet content lives in [registry/rust](../../../../registry/rust/README.md).
- Architecture policy, snippet choice, validator authoring and correctness decisions remain in the inner layers: [domain](../../../domain/README.md) and [application](../../../application/README.md).

## Related documents

- [Language adapters](../README.md)
- [Adapters layer](../../README.md)
- [Documentation and comments](../../../../docs/design/documentation.md) — rustdoc rendering and preservation
- [Provenance and storage](../../../../docs/design/provenance.md) — source identity markers
- [Repository README](../../../../README.md)
- [AGENTS.md](../../../../AGENTS.md) — repository law, including Law 1 (`STYLE-IDIOMS`) and Law 3 (`LAW-LAYERS`)
- [Rust idioms and patterns review guide](../../../../docs/rust-idioms-and-patterns-review.md)

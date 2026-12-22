# Rust language adapter

> Render a Rust page calculation with its examples and tests.

The [page renderer](pages.rs) validates names and keeps Rust syntax out of the language-neutral core. The [editing design](../../../../docs/design/semantic-editing.md) describes planned symbol extraction, AST edits and comment preservation.

## What it does not own

- Verification tool adapters live in [Rust verifiers](../../verifiers/rust/README.md).
- The [Rust catalog](../../../../catalog/rust/README.md) holds development components and their tests.
- Architecture policy, snippet choice, validator authoring and correctness decisions remain in the inner layers: [domain](../../../domain/README.md) and [application](../../../application/README.md).

## Related documents

- [Language adapters](../README.md)
- [Adapters layer](../../README.md)
- [Documentation and comments](../../../../docs/design/documentation.md) — rustdoc rendering and preservation
- [Provenance and storage](../../../../docs/design/provenance.md) — source identity markers
- [Repository README](../../../../README.md)
- [AGENTS.md](../../../../AGENTS.md) — repository law, including Law 1 (`STYLE-IDIOMS`) and Law 3 (`LAW-LAYERS`)
- [Rust idioms and patterns review guide](../../../../docs/rust-idioms-and-patterns-review.md)

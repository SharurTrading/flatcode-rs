# Rust snippets

> The Rust subtree of the snippet registry.

Rust snippet packages live beneath this directory. The generic package model is defined in [domain/snippets](../../src/domain/snippets/README.md); the language-specific support lives in the [Rust language adapter](../../src/adapters/languages/rust/README.md) and [Rust verifiers](../../src/adapters/verifiers/rust/README.md).

No snippets are published yet. Start with [one job list binding](../../docs/scope.md#first-working-change). Each package has its own directory with the manifest, implementation, contracts, documentation, validation and registry evidence. Add benchmarks and slots [when the contract needs them](../../docs/design/snippets.md#how-much-validation-is-enough).

## What it owns

- Rust snippet packages and their per-language content
- The placement of those packages in the Rust capability hierarchy

## What it does not own

- The generic package model or registry policy: [domain/snippets](../../src/domain/snippets/README.md)
- Language indexing, editing or verifier execution: [Rust language adapter](../../src/adapters/languages/rust/README.md) and [Rust verifiers](../../src/adapters/verifiers/rust/README.md)
- Benchmark and measurement execution: [Rust performance adapters](../../src/adapters/performance/rust/README.md)

## Related documents

- [Snippet registry](../README.md)
- [Documentation and comments](../../docs/design/documentation.md)
- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

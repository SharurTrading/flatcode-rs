# Verifiers

> Verification-tool adapters, grouped by target language.

The `verifiers` directory contains adapters that execute verification tools and normalize their output into per-guarantee evidence. Language-specific tooling lives beneath the language it serves.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Adapters that execute formal verifiers, model checkers and test runners
- Invocation, toolchain requirements, budgets and raw logs, owned by each adapter
- Per-guarantee evidence, and unsupported or errored states

## What it does not own

- Obligations and gating belong to [application/verification](../../application/verification/README.md).
- Evidence semantics and statuses belong to [domain/validation](../../domain/validation/README.md).
- Language indexing and source edits belong to [language adapters](../languages/README.md).

> [!WARNING]
> A timeout is not a pass.

## Subareas

| Subarea | Owns |
| --- | --- |
| [rust](rust/README.md) | Rust verification tools, including Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing and test runners |

A genuinely language-neutral tool adapter can be added at this level; language-specific tooling stays under the language it serves.

## Related documents

- [Performance adapters](../performance/README.md)
- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`) and Law 3 (`LAW-LAYERS`)

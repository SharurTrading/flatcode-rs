# Verifiers

> Verification and documentation check adapters, grouped by target language.

The `verifiers` directory contains adapters that execute verification tools and documentation checks and normalize their output into evidence. Language-specific tooling lives beneath the language it serves.

The [Rust pilot](rust/pages.rs) runs the local page checks. Publication and evidence reuse remain planned.

## What it owns

- Adapters that execute formal verifiers, model checkers, test runners and documentation checks
- Runner capability and test-category declarations for the selected verification profile
- Invocation, toolchain requirements, budgets and raw logs, owned by each adapter
- Per-guarantee evidence, and unsupported or errored states

## What it does not own

- Obligations and gating belong to [application/verification](../../application/verification/README.md).
- The [verification design](../../../docs/design/verification.md#result-states) defines evidence and result states.
- Language indexing and source edits belong to [language adapters](../languages/README.md).

> [!WARNING]
> A timeout is not a pass.

## Subareas

| Subarea | Owns |
| --- | --- |
| [rust](rust/README.md) | Rust verification tools, including Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing and test runners, plus rustdoc and doctest checks |

A genuinely language-neutral tool adapter can be added at this level; language-specific tooling stays under the language it serves.

## Related documents

- [Measurement design](../../../docs/design/performance.md#measurement-adapters)
- [Documentation and comments](../../../docs/design/documentation.md)
- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`) and Law 3 (`LAW-LAYERS`)

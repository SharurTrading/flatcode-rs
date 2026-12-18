# Performance adapters

> Benchmark and measurement tool adapters, grouped by target language.

The `performance` adapters execute measurement tools and normalize their output into performance evidence. Language-specific tooling lives beneath the language it serves.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Adapters that execute benchmark and measurement tools
- Invocation, toolchain requirements, measurement budgets and raw logs, owned by each adapter
- Normalized measurements with their tool, environment and configuration scope

## What it does not own

- Performance requirements, policies and evidence semantics belong to [domain/performance](../../domain/performance/README.md).
- Measurement orchestration and gating belong to [application/performance](../../application/performance/README.md).
- Verification tools and validation evidence belong to [verifiers](../verifiers/README.md).

## Subareas

| Subarea | Owns |
| --- | --- |
| [rust](rust/README.md) | Rust benchmark and measurement tools, including Criterion, Divan, Iai-Callgrind, DHAT, Linux perf and custom harnesses |

A language-neutral measurement adapter can be added at this level; language-specific tooling stays under the language it serves.

## Related documents

- [Performance design](../../../docs/design/performance.md)
- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

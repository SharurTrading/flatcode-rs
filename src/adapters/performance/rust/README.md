# Rust performance adapters

> Rust measurement-tool adapters that normalize their output into performance evidence.

This subarea holds the Rust benchmark and measurement tool adapters. The parent [performance adapters](../README.md) directory describes the shared boundary and rules.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Adapters for Criterion, Divan, Iai-Callgrind, DHAT, Linux perf and custom Rust benchmark harnesses
- Invocation, toolchain requirements, measurement configuration, budgets and raw logs
- Normalized measurements and tool-level failure or unsupported states

## What it does not own

- [domain/performance](../../../domain/performance/README.md) defines performance requirements and evidence semantics.
- [application/performance](../../../application/performance/README.md) derives obligations, compares candidates and gates claims.
- Verification tooling lives in the [Rust verifiers](../../verifiers/rust/README.md).
- Language indexing and source editing live in the [Rust language adapter](../../languages/rust/README.md).

## Related documents

- [Performance adapters](../README.md)
- [Performance design](../../../../docs/design/performance.md)
- [Adapters layer](../../README.md)
- [Repository README](../../../../README.md)
- [AGENTS.md](../../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

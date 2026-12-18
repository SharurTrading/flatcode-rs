# Performance

> Orchestrates performance requirements, benchmark measurement, candidate comparison and gating.

The `performance` subarea derives performance obligations, plans measurements, invokes measurement ports and gates claims on fresh performance evidence.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Deriving performance obligations from snippet declarations and architect budgets
- Planning benchmark runs against declared workloads and profiles
- Invoking measurement ports
- Recording, refreshing and invalidating performance evidence
- Comparing candidates and scheduling required benchmarks
- Blocking a claim whose required performance evidence is not established

## What it does not own

- [domain/performance](../../domain/performance/README.md) defines performance requirements, policies and evidence semantics.
- [domain/validation](../../domain/validation/README.md) defines shared evidence and status rules.
- [adapters/performance](../../adapters/performance/README.md) runs measurement tools.
- Verification orchestration belongs to [application/verification](../verification/README.md).

## Related documents

- [Performance design](../../../docs/design/performance.md)
- [Application layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

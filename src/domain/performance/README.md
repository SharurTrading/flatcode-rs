# Performance

> Performance requirements, policies and benchmark evidence semantics.

The `performance` subarea owns the language-neutral model for performance requirements, benchmark profiles and measurement evidence.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Performance requirements and budgets attached to components
- Benchmark and measurement policies
- Benchmark profiles and workload declarations
- Normalized measurement results and their scope
- The rules that decide when a performance obligation is satisfied or stale

## What it does not own

- Shared evidence, status and freshness rules belong to [validation](../validation/README.md).
- Snippet package contents and component composition belong to [snippets](../snippets/README.md) and [architecture](../architecture/README.md).
- Measurement orchestration and gating belong to [application/performance](../../application/performance/README.md).
- Tool invocation and output normalization belong to [adapters/performance](../../adapters/performance/README.md).

## Related documents

- [Performance design](../../../docs/design/performance.md)
- [Domain layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`) and Law 3 (`LAW-LAYERS`)

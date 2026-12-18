# Validation

> The validation model: guarantees, assumptions, obligations, evidence and statuses.

The `validation` subarea owns the validation model. It defines what counts as evidence, not how a tool is invoked.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Guarantees and assumptions
- Validation requirements and obligations
- Evidence and statuses
- The rules that decide when an obligation is satisfied or stale

## What it does not own

- Tool invocation, freshness orchestration and gating belong to [application/verification](../../application/verification/README.md) and [adapters/verifiers](../../adapters/verifiers/README.md).
- Performance-specific obligations, benchmark policies and measurement evidence live in [performance](../performance/README.md); the shared evidence and status rules still apply to them.

> [!NOTE]
> `Proven` and `Passed` remain distinct states.

## Related documents

- [Domain layer](../README.md)
- [Performance](../performance/README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

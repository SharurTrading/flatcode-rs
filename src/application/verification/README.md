# Verification

> Orchestrates validation for the current claim and blocks a claim whose obligations are not established.

The `verification` subarea orchestrates validation for the current claim: deriving obligations from snippet validation requirements and gating the claim on fresh evidence.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Reading snippet validation requirements and deriving obligations
- Negotiating the selected verification profile against test-category, runner-capability and tool requirements
- Invoking verifier ports
- Recording and refreshing evidence, and invalidating stale results
- Blocking a claim whose obligations are not established

## What it does not own

- [domain/validation](../../domain/validation/README.md) defines status semantics.
- [adapters/verifiers](../../adapters/verifiers/README.md) run verification tools directly.
- Performance obligations, benchmark orchestration and performance gates belong to [performance](../performance/README.md).
- Validation travels with the snippet, as Law 2 (`LAW-VALIDATION`) requires; see [AGENTS.md](../../../AGENTS.md).

## Related documents

- [Application layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

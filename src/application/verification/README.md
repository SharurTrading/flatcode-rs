# Verification

> Orchestrates validation for the current claim and blocks a claim whose obligations are not established.

The `verification` subarea orchestrates validation for the current claim: deriving obligations from snippet validation requirements and gating the claim on fresh evidence.

The [impact planner](plan.rs) compares the embedded catalog with a prior inventory and uses [the catalog rebuild planner](../../../catalog/rust/data/graphs/planning/rebuild_plan.rs) to order affected checks. It operates on module inputs and the shared build configuration. The [local runner](execution.rs) resolves the selected modules with their prerequisites and checks their test and proof coverage in a disposable project. A repeat development run can reuse one complete local result after checking live inputs and exact coverage. [Registry receipts](../receipts/mod.rs) still require independent approval.

## What it owns

- Reading snippet validation requirements and deriving obligations
- Negotiating the selected verification profile against test-category, runner-capability and tool requirements
- Invoking verifier ports
- Recording and refreshing evidence, and invalidating stale results
- Blocking a claim whose obligations are not established

## What it does not own

- The [verification design](../../../docs/design/verification.md#result-states) defines result states.
- [adapters/verifiers](../../adapters/verifiers/README.md) run verification tools directly.
- The [performance design](../../../docs/design/performance.md) covers benchmark obligations and gates.
- Validation travels with the snippet, as Law 2 (`LAW-VALIDATION`) requires; see [AGENTS.md](../../../AGENTS.md).

## Related documents

- [Application layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

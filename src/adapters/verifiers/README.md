# Verifiers

> Adapters that execute verification tools and normalize their output into per-guarantee evidence.

The `verifiers` subarea is the verification-tool boundary of the adapter layer. Its adapters run verification tools for a snippet's declared checks and report evidence per guarantee.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Adapters for Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing, test runners (including Cargo and Nextest), and performance measurement used by a snippet's declared checks
- Invocation, toolchain requirements, budgets and raw logs, owned by each adapter
- Per-guarantee evidence, and unsupported or errored states

## What it does not own

- [application/verification](../../application/verification/README.md) derives obligations from the model in [domain/validation](../../domain/validation/README.md).
- Adapters do not decide whether a shortcoming is acceptable or whether a timeout is a pass.

> [!WARNING]
> A timeout is not a pass.

## Related documents

- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

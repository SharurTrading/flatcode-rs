# Rust verifiers

> Rust verification-tool adapters that normalize their output into per-guarantee evidence.

This subarea holds the Rust verification tool adapters. The parent [verifiers](../README.md) directory describes the shared boundary and rules.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Adapters for Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing and test runners (including Cargo and Nextest)
- Invocation, toolchain requirements, budgets and raw logs, owned by each adapter
- Per-guarantee evidence, and unsupported or errored states

## What it does not own

- [application/verification](../../../application/verification/README.md) derives obligations from the model in [domain/validation](../../../domain/validation/README.md).
- Adapters do not decide whether a shortcoming is acceptable or whether a timeout is a pass.
- Language indexing and source editing live in the [Rust language adapter](../../languages/rust/README.md).

## Related documents

- [Performance adapters](../../performance/README.md)
- [Verifiers](../README.md)
- [Adapters layer](../../README.md)
- [Repository README](../../../../README.md)
- [AGENTS.md](../../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

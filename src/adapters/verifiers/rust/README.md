# Rust verifiers

> Rust verification and documentation check adapters that normalize their output into evidence.

This subarea holds the Rust verification and documentation check adapters. The parent [verifiers](../README.md) directory describes the shared boundary and rules.

The [page verifier](pages.rs) runs the emitted Rust tests and doctest. Z3 checks the two mathematical quotient bounds separately.

## What it owns

- Adapters for Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing and test runners (including Cargo and Nextest)
- Documentation checks: rustdoc builds, intra-doc links and doctest execution
- Invocation, toolchain requirements, budgets and raw logs, owned by each adapter
- Per-guarantee evidence, and unsupported or errored states

## What it does not own

- [application/verification](../../../application/verification/README.md) derives obligations from the [verification model](../../../../docs/design/verification.md#evidence-and-obligations).
- Adapters do not decide whether a shortcoming is acceptable or whether a timeout is a pass.
- Language indexing and source editing live in the [Rust language adapter](../../languages/rust/README.md).

## Related documents

- [Measurement design](../../../../docs/design/performance.md#measurement-adapters)
- [Documentation and comments](../../../../docs/design/documentation.md)
- [Verifiers](../README.md)
- [Adapters layer](../../README.md)
- [Repository README](../../../../README.md)
- [AGENTS.md](../../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

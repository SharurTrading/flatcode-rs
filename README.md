# Flatcode

Flatcode is an architecture-first, verification-driven software synthesis engine.
The aim is to let small local models build and change software by selecting,
configuring, and composing verified snippets, while deterministic tooling owns
architecture, context, source transformation, and verification.

Status: initial scaffold. Only the crate shell and CLI option handling exist so
far. The domain directories under `src/` are reserved for future modules and are
not wired into the crate yet.

## Layout

| Path | Future responsibility |
| --- | --- |
| `src/architecture/` | Intended architecture: stable entities, ownership, dependencies, interfaces, contracts, invariants, and reconciliation with observed code. |
| `src/symbols/` | Observed source index: functions, types, traits, and their relationships. |
| `src/snippets/` | Versioned snippet packages, parameters, contracts, composition recipes, and provenance. |
| `src/editing/` | Deterministic semantic source operations and AST transforms. |
| `src/verification/` | Running validators and recording proof, test, and check evidence. |
| `src/transactions/` | Atomic propose, apply, verify, roll back, and commit operations. |
| `src/slots/` | Typed implementation slots and their dependency graph. |
| `src/context/` | Minimal task-scoped context assembled for a model or human. |
| `src/adapters/` | Boundaries to external tools such as Cargo, rust-analyzer, Verus, and Git. |

Deferred until the engine has a working core: inference, the native harness,
MCP, and the GUI. The engine is intended to be usable without any of them.

## Development

```sh
cargo check
cargo test
cargo run -- --help
cargo run -- --version
```

The crate currently has no dependencies.

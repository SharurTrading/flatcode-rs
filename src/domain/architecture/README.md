# Architecture

> The intended architecture of a target project and its comparison with observed code.

The `architecture` subarea owns the intended architecture of a target project — not Flatcode's own layering.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Stable entities and addresses
- Ownership, dependencies, interfaces and contracts
- Project documentation overlays for interfaces, keyed to entity identities
- Invariants
- Human-authored architecture rules
- The comparison between intended and observed architecture

## What it does not own

- Source-fact extraction lives in [adapters/languages/rust](../../adapters/languages/rust/README.md).
- Code editing lives in [application/editing](../../application/editing/README.md) and [adapters/languages/rust](../../adapters/languages/rust/README.md).
- Running validators lives in [adapters/verifiers](../../adapters/verifiers/README.md).

## Related documents

- [Domain layer](../README.md)
- [Documentation and comments](../../../docs/design/documentation.md) — project overlays, rendering and preservation
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

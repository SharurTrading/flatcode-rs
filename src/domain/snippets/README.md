# Snippets

> The language-neutral snippet package model and its composition.

The `snippets` subarea owns the language-neutral snippet package model and how snippets compose.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Manifests and parameter schemas
- Guarantees and assumptions
- Composition recipes
- Provenance and validity rules

## What it does not own

- Source editing lives in [application/editing](../../application/editing/README.md) and [adapters/rust](../../adapters/rust/README.md).
- Validator execution lives in [adapters/verifiers](../../adapters/verifiers/README.md).
- The [architecture](../architecture/README.md) subarea owns the target project's architecture.
- Discovery and selection are application-layer use cases, added once they exist; see the [application layer](../../application/README.md).

## Related documents

- [Domain layer](../README.md)
- [Validation](../validation/README.md) — guarantees, assumptions, obligations and evidence
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

# Symbols

> The observed symbol model, linked to architecture identities where possible.

The `symbols` subarea owns the observed symbol model.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Functions, types, traits, modules and their relationships
- Observed doc comments and their attachment to symbols
- Links from observed symbols to [architecture](../architecture/README.md) identities where possible

## What it does not own

- Source extraction (rust-analyzer, syntax parsing, compiler data) lives in [adapters/languages/rust](../../adapters/languages/rust/README.md).
- The model is derived data and does not define intent.
- Querying and context assembly belong to the [application layer](../../application/README.md), with context assembly in [application/context](../../application/context/README.md).

## Related documents

- [Domain layer](../README.md)
- [Documentation and comments](../../../docs/design/documentation.md) — observed docs and attachment rules
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

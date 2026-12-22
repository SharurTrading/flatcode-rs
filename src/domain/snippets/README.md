# Snippets

> The language-neutral snippet package model and its composition.

The `snippets` subarea owns the language-neutral snippet package model and how snippets compose.

[Contract](contract.rs) checks the mapping between guarantees and required checks. Package composition remains planned.

## What it owns

- Manifests and parameter schemas
- Guarantees and assumptions
- Composition recipes
- Documentation templates, required doc sections and doc examples in the package model
- Optional performance declarations and benchmark references in the package model
- Provenance and validity rules

## Other responsibilities

- The [application catalog](../../application/catalog/mod.rs) handles discovery and selection.
- [Verifiers](../../adapters/verifiers/README.md) run checks. The [measurement design](../../../docs/design/performance.md#measurement-adapters) covers benchmark tools.
- See the [architecture model](../../../docs/design/architecture-model.md) for project structure and [semantic editing](../../../docs/design/semantic-editing.md) for planned source edits.

## Related documents

- [Domain layer](../README.md)
- [Validation](../../../docs/design/verification.md#evidence-and-obligations) — guarantees, assumptions, obligations and evidence
- [Performance](../../../docs/design/performance.md) — performance requirements, benchmarks and measurement evidence
- [Documentation and comments](../../../docs/design/documentation.md) — API documentation, required sections and examples
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

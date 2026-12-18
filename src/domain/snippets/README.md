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

## What it does not own

- Source editing lives in [application/editing](../../application/editing/README.md) and [adapters/languages/rust](../../adapters/languages/rust/README.md).
- Validator execution lives in [adapters/verifiers](../../adapters/verifiers/README.md); performance tool execution lives in [adapters/performance](../../adapters/performance/README.md).
- Performance requirements, policies and measurement evidence semantics live in [domain/performance](../performance/README.md).
- The [architecture](../architecture/README.md) subarea owns the target project's architecture.
- Discovery and selection are application-layer use cases, added once they exist; see the [application layer](../../application/README.md).

## Related documents

- [Domain layer](../README.md)
- [Validation](../validation/README.md) — guarantees, assumptions, obligations and evidence
- [Performance](../performance/README.md) — performance requirements, benchmarks and measurement evidence
- [Documentation and comments](../../../docs/design/documentation.md) — API documentation, required sections and examples
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`)

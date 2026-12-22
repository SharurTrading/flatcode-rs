# Domain

> The pure, language-neutral core of Flatcode.

The `domain` layer defines the language-neutral model and invariants that the outer layers may depend on. It is the innermost layer and has no I/O, process, filesystem, network, database, UI, model-provider or language-tooling dependencies.

[Snippet contracts](snippets/contract.rs) validate declarations and check mappings. [Blueprints](blueprint.rs) describe the design, [features](features.rs) describe reusable capabilities and [contracts](contracts.rs) record application obligations.

## What it owns

- Language-neutral entities, value objects, relationships and invariants
- The pure models of its subareas

## What it does not own

- Dependencies on any other Flatcode layer or on I/O, processes, filesystems, networks, databases, UIs, model providers or language tooling
- Rust syntax, ASTs, Cargo and verifier details — see the [adapters layer](../adapters/README.md)

## Subareas

Subareas grow only when a concept is needed.

| Subarea | Owns |
| --- | --- |
| [architecture](architecture/README.md) | The intended architecture and its comparison with observed code |
| [snippets](snippets/README.md) | Versioned snippet packages and their composition model |
| [validation](validation/README.md) | Guarantees, validation requirements, obligations, evidence and statuses |
| [performance](performance/README.md) | Performance requirements, policies, benchmark profiles and measurement evidence |
| [slots](slots/README.md) | Typed architecture, implementation and verification slots |
| [symbols](symbols/README.md) | The observed symbol model |

## Related documents

- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

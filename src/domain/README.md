# Domain

> The pure, language-neutral core of Flatcode.

The `domain` layer defines the language-neutral model and invariants that the outer layers may depend on. It is the innermost layer and has no I/O, process, filesystem, network, database, UI, model-provider or language-tooling dependencies.

[Snippet contracts](snippets/contract.rs) validate declarations and check mappings. [Blueprints](blueprint.rs) describe the design, [features](features.rs) describe reusable capabilities and [contracts](contracts.rs) record application obligations.

## Design references

The [architecture model](../../docs/design/architecture-model.md) describes project identity and observed symbols. The [snippet design](../../docs/design/snippets.md#typed-slots) covers slots. See [verification](../../docs/design/verification.md) and [performance](../../docs/design/performance.md) for evidence and measurement policies.

## Related documents

- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

# Application

> Use cases and outbound port definitions for Flatcode.

The `application` layer owns use cases and orchestration. It may depend on the [domain layer](../domain/README.md) but not on the [adapters](../adapters/README.md) or [interfaces](../interfaces/README.md) layers. Outbound port traits are defined here, or in the use-case module that needs them; adapters implement them.

[Blueprints](blueprint.rs) resolve declared patterns into one dependency graph. [Pages](pages.rs) handles contract inspection, binding previews and local verification. The [catalog](catalog/mod.rs) resolves compatible components. [Transactions](transactions/mod.rs) build and replay local projects. [Receipts](receipts/mod.rs) handle candidate evidence, reruns and release trust.

[Context](context/README.md) selects interfaces for an assignment. [Verification](verification/README.md) coordinates checks and evidence.

## Design references

The plans for [semantic editing](../../docs/design/semantic-editing.md) and [performance requirements](../../docs/design/performance.md#performance-requirements-and-policies) describe how those use cases fit into the application layer.

## Related documents

- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

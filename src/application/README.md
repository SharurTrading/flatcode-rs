# Application

> Use cases and outbound port definitions for Flatcode.

The `application` layer owns use cases and orchestration. It may depend on the [domain layer](../domain/README.md) but not on the [adapters](../adapters/README.md) or [interfaces](../interfaces/README.md) layers. Outbound port traits are defined here, or in the use-case module that needs them; adapters implement them.

[Blueprints](blueprint.rs) resolve declared patterns into one dependency graph. [Pages](pages.rs) handles contract inspection, binding previews and local verification. The [catalog](catalog/mod.rs) resolves compatible components. [Transactions](transactions/mod.rs) build and replay local projects. [Receipts](receipts/mod.rs) handle candidate evidence, reruns and release trust.

## What it owns

- Use cases and orchestration
- Outbound port traits

## What it does not own

- Dependencies on `adapters` or `interfaces`
- Rust syntax, Cargo, verifier, benchmark-tool, storage, model-provider or LLM types

## Subareas

Subareas present now:

| Subarea | Owns |
| --- | --- |
| [editing](editing/README.md) | Semantic edit plans and the source-edit port |
| [verification](verification/README.md) | Obligation orchestration, freshness and gates |
| [performance](performance/README.md) | Performance obligations, benchmark orchestration, comparison and gates |
| [transactions](transactions/README.md) | Atomic plan, edit, verify and commit or rollback |
| [context](context/README.md) | Task-scoped context assembly |

Registry, composition and scheduling use cases are added as they are built.

## Related documents

- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

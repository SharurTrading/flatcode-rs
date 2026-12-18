# Context

> Task-scoped context assembly, shared by model and human interfaces.

The `context` subarea assembles context for a single task and serves it to both model and human interfaces.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- The smallest architecture, symbol, guarantee, snippet and constraint set needed to act on one task
- One representation of that context for a model and a human interface

## What it does not own

- It is not a conversation store or a cache of model summaries; it rebuilds context from persistent project state.
- Retrieval or embedding adapters are added only when needed.

## Related documents

- [Application layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

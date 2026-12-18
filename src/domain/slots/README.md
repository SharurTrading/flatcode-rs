# Slots

> An explicit gap in the architecture, business logic or evidence.

A [typed slot](../../../docs/design/snippets.md#typed-slots) describes what is missing, who owns it and which claims are blocked. In the Rust pilot the scheduler exposes one business rule through an implementation slot.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- The identity, owner, purpose, contract, constraints, dependencies, status and readiness of each slot

## What it does not own

- Scheduling use cases belong to the [application layer](../../application/README.md) and are added as they are built.

## Related documents

- [Domain layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

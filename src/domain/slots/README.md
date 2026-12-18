# Slots

> Typed implementation slots: the unit of work that can be scheduled, given context, filled and verified.

The `slots` subarea owns typed implementation slots. A slot is the unit of work that can be scheduled, given context, filled and verified; it is not a file or an empty function body.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- The location, contract, status, dependencies and readiness of a typed implementation slot

## What it does not own

- Scheduling use cases belong to the [application layer](../../application/README.md) and are added as they are built.

## Related documents

- [Domain layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

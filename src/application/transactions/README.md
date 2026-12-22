# Transactions

> Atomic changes across the architecture graph and source, with the claim and evidence that justify them.

The `transactions` subarea coordinates atomic changes across the architecture graph and source. It also records the claim and the fresh evidence that justified it.

The [local pilot](project.rs) creates a new project or reconstructs an accepted snapshot. A failed check discards the staging directory. It does not edit an existing project.

## What it owns

- The transaction lifecycle: plan, apply, validate, verify and commit or roll back
- The recorded claim and the fresh evidence that justified it

## What it does not own

- Individual source edits belong to the [editing design](../../../docs/design/semantic-editing.md) and [adapters/languages/rust](../../adapters/languages/rust/README.md).
- Architecture rules belong to the [architecture model](../../../docs/design/architecture-model.md#architecture-is-an-enforced-contract).
- Validators belong to [adapters/verifiers](../../adapters/verifiers/README.md).

It coordinates these pieces.

## Related documents

- [Application layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`) and Law 3 (`LAW-LAYERS`)

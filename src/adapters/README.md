# Adapters

> Outbound implementations of the ports defined by the application layer.

The `adapters` layer implements the outbound ports defined by the [application layer](../application/README.md). Adapters may depend on the application and [domain](../domain/README.md) layers.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Implementations of outbound ports defined by the application layer

## What it does not own

- Adapters contain no policy.
- Interfaces do not call adapters directly; the composition root wires concrete adapters.
- No adapter may leak its tool types into a domain or application signature.

## Subareas

Subareas present now:

| Subarea | Owns |
| --- | --- |
| [rust](rust/README.md) | Rust source indexing, symbol extraction and deterministic AST edits |
| [verifiers](verifiers/README.md) | Adapters for Verus, Kani, Loom, Shuttle, Miri, proptest, fuzzing, test runners and performance measurement |

Storage, Git and model-provider adapters are added when their ports exist.

## Related documents

- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

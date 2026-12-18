# Adapters

> Outbound implementations of the ports defined by the application layer.

The `adapters` layer implements the outbound ports defined by the [application layer](../application/README.md). Adapters may depend on the application and [domain](../domain/README.md) layers. Language-specific adapters, verification tools and benchmark measurement tools are grouped by target language.

## What it owns

- Implementations of outbound ports defined by the application layer
- Language adapters, verification tool adapters and performance measurement adapters, grouped by language

## What it does not own

- Adapters contain no policy.
- Interfaces do not call adapters directly; the composition root wires concrete adapters.
- No adapter may leak its tool types into a domain or application signature.

## Subareas

| Subarea | Owns |
| --- | --- |
| [languages](languages/README.md) | Per-language source indexing, symbol extraction and AST edits; currently Rust |
| [verifiers](verifiers/README.md) | Verification tool adapters grouped by language; currently Rust |
| [performance](performance/README.md) | Benchmark and measurement tool adapters grouped by language; currently Rust |

Storage, Git and model-provider adapters are added when their ports exist.

## Related documents

- [Performance design](../../docs/design/performance.md)
- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

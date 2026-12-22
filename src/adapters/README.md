# Adapters

> Outbound implementations of the ports defined by the application layer.

The `adapters` layer implements the outbound ports defined by the [application layer](../application/README.md). Adapters may depend on the application and [domain](../domain/README.md) layers. Language-specific adapters, verification tools and benchmark measurement tools are grouped by target language.

## Implementations

| Module | Responsibility |
| --- | --- |
| [Projects](projects/mod.rs) | Generate, stage and check local projects |
| [Receipts](receipts/mod.rs) | Store local evidence, fingerprint tools and verify releases |
| [Languages](languages/README.md) | Render Rust source for the page calculation |
| [Verifiers](verifiers/README.md) | Run Rust checks for the page calculation |

The composition root connects these implementations to the application. Policy stays in the inner layers.

## Related documents

- [Performance design](../../docs/design/performance.md)
- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

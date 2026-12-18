# Editing

> Semantic edit plans and the source-edit port.

The `editing` subarea owns semantic edit plans and the source-edit port passed to adapters.

> [!IMPORTANT]
> Reserved module boundary. Not wired into the crate yet.

## What it owns

- Semantic edit plans
- The use cases that produce them: insert, replace, rename, bind names and request import management as a transaction needs
- Documentation rendering requests and comment-preserving edit plans
- The source-edit port passed to adapters

## What it does not own

- AST manipulation lives in [adapters/languages/rust](../../adapters/languages/rust/README.md).
- Permissions come from [architecture](../../domain/architecture/README.md) and [snippets](../../domain/snippets/README.md).
- [Verification](../verification/README.md) establishes correctness.

## Related documents

- [Application layer](../README.md)
- [Documentation and comments](../../../docs/design/documentation.md) — rendering, overlays and preservation
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

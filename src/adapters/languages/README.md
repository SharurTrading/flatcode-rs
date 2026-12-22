# Languages

> Per-language source adapters, one subtree per target language.

The `languages` directory holds the adapters that teach Flatcode to understand and modify a target language. Rust is the only language present at this point. A new language adds its own subtree here, together with its verifier and snippet subtrees; the core layers stay language-neutral.

The [Rust renderer](rust/pages.rs) produces a standalone page calculation with its examples and tests.

## What it owns

- Per-language source indexing, symbol extraction, syntax and AST types
- Deterministic source edits and language-specific code generation

## What it does not own

- Verification tool drivers live in [verifiers](../verifiers/README.md), grouped by language.
- The [Rust catalog](../../../catalog/rust/README.md) holds development components and their tests.
- Architecture policy, snippet choice and correctness decisions belong to the inner layers.

## Subareas

| Subarea | Owns |
| --- | --- |
| [rust](rust/README.md) | Rust source rendering for the page calculation |

A new language adapter is added beside `rust/` without changing the language-neutral core.

## Related documents

- [Adapters layer](../README.md)
- [Repository README](../../../README.md)
- [AGENTS.md](../../../AGENTS.md) — repository law, including Law 3 (`LAW-LAYERS`)

# Snippet registry

> Validated, reusable snippet packages, grouped first by target language.

Start with the [package design](../docs/design/snippets.md) and its [validation criteria](../docs/design/snippets.md#how-much-validation-is-enough). [Law 2](../AGENTS.md#law-2--validation-travels-with-the-snippet-law-validation) governs published evidence.

## What it owns

- Versioned snippet packages, grouped first by target language and then by capability
- Implementation, documentation, contracts, validation and any applicable benchmarks and slots
- Batch submission manifests under [batches](batches/README.md), and the registry-stage evidence that CI/CD publishes with a package

## What it does not own

- Package and registry semantics: [domain/snippets](../src/domain/snippets/README.md)
- Registry search, instantiation and orchestration: [application](../src/application/README.md)
- Verification tool execution and evidence normalization: [adapters/verifiers](../src/adapters/verifiers/README.md)
- Benchmark tool execution and measurement normalization: [adapters/performance](../src/adapters/performance/README.md)

## Languages

| Language | Holds |
| --- | --- |
| [rust](rust/README.md#where-a-package-lives) | Rust package layout, stable IDs and [catalog search](../docs/design/snippets.md#discovery-and-compatibility) |

No snippets are published yet. A new target language adds a sibling of `rust/`, paired with its language and verifier adapters under `src/adapters/`.

## Related documents

- [Snippet batches](batches/README.md)
- [Repository workflow](../docs/workflow.md)
- [Repository README](../README.md)
- [Performance design](../docs/design/performance.md)
- [Verification design](../docs/design/verification.md)
- [Documentation and comments](../docs/design/documentation.md)
- [AGENTS.md](../AGENTS.md) — repository law, including Law 2 (`LAW-VALIDATION`) and Law 7 (`WF-GITHUB`)

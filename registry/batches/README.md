# Snippet batches

> Submission manifests for batches of snippet packages entering the registry.

A snippet batch is submitted by pull request. The PR adds one or more snippet packages under `registry/<language>/...` and a batch manifest under `registry/batches/`. The PR Gate validates the manifest and the minimum package structure; the frontier review in [the repository workflow](../../docs/workflow.md#frontier-review) decides whether the batch is approved. `registry/batches/` holds batch manifests and its README; package content and evidence stay in the package directories.

The maintainer may adjust this format after the first frontier review of [M1](../../docs/scope.md); until then the gate enforces the format below.

## Manifest

Create `registry/batches/<batch-id>.toml`, where the file name matches `id`. The manifest declares the packages in the batch and nothing that belongs in a package manifest, contract or evidence record.

```toml
schema = 1
id = "batch-2026-001"
title = "Core collection primitives"
summary = "Adds binary search and sorted insertion."

[[packages]]
snippet = "collections.binary_search"
version = "1.3.0"
path = "registry/rust/collections/binary_search"

[[packages]]
snippet = "collections.sorted_insert"
version = "2.1.0"
path = "registry/rust/collections/sorted_insert"
```

| Field | Requirement |
| --- | --- |
| `schema` | Must be `1` for this version of the gate |
| `id` | Lowercase batch identifier; must match the file name |
| `title` | Short name for the batch |
| `summary` | What the batch adds or changes |
| `packages` | One or more entries, each with a unique snippet ID, exact version and repository-relative package path |

A package path must stay under `registry/`, may not use `..`, and may not be inside `registry/batches/`. Each listed package must exist at the PR head commit. The current gate requires:

- `manifest.toml`
- `implementation/` with at least one file
- `validation/` with at least one file
- `evidence/registry/` with at least one file; the bootstrap gate checks presence, while receipt content and scope are reviewed and will be schema-checked when the engine exists

The complete package design remains [the snippet design](../../docs/design/snippets.md#package-layout): implementation, documentation, contracts, validation, benchmarks, slots and registry-stage evidence are versioned together. The minimum above is only what the bootstrap gate can verify before the engine exists. A PR may change package files and batch manifests; the registry, language and batch README files are exempt from batch coverage, package READMEs are package content, and any other file under `registry/batches/` is rejected.

## Submission process

1. Open an issue using the **Snippet batch** form, or link an existing issue that covers the batch.
2. Add the packages and the batch manifest.
3. Open a PR labelled `type:snippet`, with one `difficulty:*` label and at least `area:registry`. Link the issue, complete the PR template, and add `review:astra-requested`.
4. The PR Gate checks the batch manifest, package minimum, `area:registry`, labels, links, follow-up issues and review record. CI checks documentation and the repository tests.
5. A frontier reviewer at Astra 6.3 or better reviews the batch and records the verdict as described in [the workflow](../../docs/workflow.md#frontier-review). The maintainer posts the record and applies `review:astra-approved` only for an approving review of the current commit.
6. Record any follow-up as an issue before the PR is accepted. A follow-up is not hidden in the PR body or review comment.

## Registry CI/CD

The repository's CI/CD is intended to execute the snippet's required registry-stage validators and benchmarks, produce scoped receipts, and attest the run under the execution profile in the package. The registry-stage receipts ship in the package and are part of the package digest; see [verification](../../docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse).

The bootstrap gate in this repository verifies structure and the PR process. It does not yet execute snippet validators or benchmarks, because the engine is not implemented. That execution path is part of [the M1 review](https://github.com/SharurTrading/flatcode-rs/issues/1).

## Consumer choice

Registry CI/CD is shared validation infrastructure, not a mandatory dependency. A consuming project can:

- trust the registry-stage evidence for a pinned package within its recorded scope and its own trust policy; or
- import the tests, validators and benchmarks it wants and run them itself.

Either way, the project still owns its instantiation, composition, project-stage and target-environment obligations. Imported tests remain protected snippet content; changing them is a new version or variant. The full rules are in [verification](../../docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse).

## Related documents

- [Repository workflow](../../docs/workflow.md)
- [Snippet design](../../docs/design/snippets.md)
- [Verification](../../docs/design/verification.md)
- [Provenance and storage](../../docs/design/provenance.md)
- [Snippet registry](../README.md)

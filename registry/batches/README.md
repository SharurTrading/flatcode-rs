# Snippet batches

> Submission manifests for batches of snippet packages entering the registry.

Use a batch PR for publication. For [local development](../../docs/workflow.md#direct-pushes-through-mvp), exercise the pipeline with an unpublished fixture. Keep fixtures outside the published registry. A local test pass cannot publish a package.

The [PR Gate](../../.github/workflow-policy.json) checks the submission structure. The [Rust MVP](https://github.com/SharurTrading/flatcode-rs/issues/4) will add execution and replay. The gate does not yet run validators or benchmarks.

## Manifest

Create `registry/batches/<batch-id>.toml` with a file name matching `id`. This illustrative `job-list-001.toml` lists one package. Its contract and evidence stay in the package directory.

```toml
schema = 1
id = "job-list-001"
title = "Full pages in a job list"
summary = "Adds floor division for positive divisors."

[[packages]]
snippet = "numeric.floor_div"
version = "1.0.0"
path = "registry/rust/numeric/floor_div"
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

See the [full package layout](../../docs/design/snippets.md#package-layout) for contracts, docs, checks, optional benchmarks and slots. Registry, language and batch index READMEs are exempt from batch coverage. A package README belongs to its package. Only batch manifests and this README belong in `registry/batches/`.

## Submission process

1. Open an issue using the **Snippet batch** form, or link an existing issue that covers the batch.
2. Add the packages and the batch manifest.
3. Open a PR labelled `type:snippet`, with one `difficulty:*` label and at least `area:registry`. Link the issue, complete the PR template, and add `review:astra-requested`.
4. The PR Gate checks the batch manifest, package minimum, `area:registry`, labels, links, follow-up issues and review record. CI checks documentation and the repository tests.
5. A frontier reviewer at Astra 6.3 or better reviews the batch and records the verdict as described in [the workflow](../../docs/workflow.md#frontier-review). The maintainer posts the record and applies `review:astra-approved` only for an approving review of the current commit.
6. Record any follow-up as an issue before the PR is accepted. A follow-up is not hidden in the PR body or review comment.

## Registry CI/CD

The planned [registry workflow](../../docs/workflow.md#registry-cicd-and-consumer-choice) runs checks, seals the package and obtains independent review on the final commit. Test that removing a required receipt, changing a binding or weakening a check prevents reuse. Consumers may [trust matching results or rerun protected checks](../../docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse). They still own later validation stages.

## Related documents

- [Repository workflow](../../docs/workflow.md)
- [Snippet design](../../docs/design/snippets.md)
- [Verification](../../docs/design/verification.md)
- [Provenance and storage](../../docs/design/provenance.md)
- [Snippet registry](../README.md)

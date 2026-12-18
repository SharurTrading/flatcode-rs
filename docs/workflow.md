# Repository workflow

> How Flatcode turns issues, pull requests, CI checks and frontier review into reviewed, traceable changes.

This is the initial repository workflow. [AGENTS.md](../AGENTS.md) Law 7 (`WF-GITHUB`) is binding; this guide explains how to satisfy it. [The first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1) asks a frontier reviewer at Astra 6.3 or better to finalise the scope, goals, CI/CD process and small-model experiment ideas, so this workflow is also part of that review.

The process has three simple rules: work and follow-ups live in issues; every change carries its mandatory labels and evidence; architecture, workflow and snippet changes need a recorded frontier approval for the exact reviewed commit.

## Records and authority

| Record | Authority |
| --- | --- |
| GitHub issues | Work items, open questions and follow-ups |
| GitHub milestones | Committed scope; M1 is [the first milestone](https://github.com/SharurTrading/flatcode-rs/milestone/1) |
| Design documents | Decisions and their rationale |
| Pull requests | Changes and their validation |
| CI and PR gates | Automated checks; a failed gate is not a pass |
| Review record and `review:astra-approved` | Frontier approval for one commit, applied by the maintainer |

If something is not in an issue, it is not tracked. Do not leave a known follow-up only in a design document caveat, a PR description, a review comment or a code comment.

## Issues

Every unit of work is an issue. An issue states one problem or deliverable, links its source material and belongs to a milestone. New work discovered during implementation, review or testing becomes a new issue before the change is accepted.

Use the issue forms in [`.github/ISSUE_TEMPLATE`](../.github/ISSUE_TEMPLATE) when creating issues through GitHub. The forms apply a `type:*` label, and most also apply a starting `area:*` label; add the matching `difficulty:*`, `priority:*` and any additional `area:*` labels, then choose a milestone. Agents using the CLI or API must supply the labels directly and end the body with the Law 5 attribution line.

Every issue must have:

- exactly one `type:*` label;
- exactly one `difficulty:*` label;
- exactly one `priority:*` label;
- at least one `area:*` label;
- one milestone.

The Issue Gate validates these requirements. Missing metadata adds `status:needs-triage` to the issue and fails the check; it is removed when the issue is compliant. The label is visible even though issue-triggered workflow failures are not shown on the issue page. AI-authored issue bodies still follow Law 5; the gate does not enforce attribution on issues, and the reviewer checks it on PRs and review records.

An open question in a design document is not resolved by leaving it there. It is reviewed in the M1 review issue, and after that review any remaining question must be its own issue with the labels above.

## Mandatory labels

The labels are defined in [`.github/workflow-policy.json`](../.github/workflow-policy.json). The default GitHub labels are not part of this taxonomy.

| Family | On an issue | On a pull request | Values |
| --- | --- | --- | --- |
| `type` | Exactly one | Exactly one | `type:architecture`, `type:workflow`, `type:snippet`, `type:bug`, `type:docs`, `type:research`, `type:chore` |
| `difficulty` | Exactly one | Exactly one | `difficulty:small`, `difficulty:medium`, `difficulty:large` |
| `priority` | Exactly one | Inherited from linked issues | `priority:p0`, `priority:p1`, `priority:p2` |
| `area` | At least one | At least one | Lifecycle, architecture and mechanism areas listed in the policy |
| `review` | Requested when asking for review; approval label applied after an approving record | `review:astra-requested` to queue; `review:astra-approved` required for architecture, workflow and snippet PRs | `review:astra-requested`, `review:astra-approved` |
| `status` | Gate-managed | — | `status:needs-triage` |

Use `area:architecture` for the architecture model, `area:provenance` for storage, identity and evidence records, `area:snippets` for snippet composition and versions, `area:registry` for packages and batches, `area:verification` for validation and certification, `area:performance` for benchmarks and budgets, `area:documentation` for documentation, `area:editing` for semantic editing, `area:lifecycle` for development stages, `area:specialist` for research assistance, `area:evaluation` for evaluation and `area:workflow` for this process.

`priority:p0` blocks the M1 baseline or a release. `priority:p1` is needed to complete M1. `priority:p2` is a refinement or research question that may close with a recorded scope decision. `difficulty:small` is a bounded decision or edit; `difficulty:medium` is one mechanism; `difficulty:large` is cross-cutting work or unresolved alternatives.

A PR does not need a `priority` label because its linked issues carry priority and milestone. Add `review:astra-requested` when opening an architecture, workflow or snippet PR. It is a queue marker: the PR Gate requires the approval label and record, not the request label.

## Pull requests

Use the [pull request template](../.github/PULL_REQUEST_TEMPLATE.md). A PR links at least one open issue, states its scope and non-goals, and lists what it does not change. The PR body must contain these sections with real content:

| Section | When required | What it establishes |
| --- | --- | --- |
| `Summary` | Always | What changed and why |
| `Linked issues` | Always | At least one open issue; use `Closes #N`, `Refs #N` or `Part of #N` |
| `Scope and non-goals` | Always | The boundary of the change |
| `Validation` | Always | Commands, results and evidence links |
| `Follow-ups` | Always | Issue links, or `None.` |
| `Architecture impact` | When frontier review is required | The design decisions and boundaries affected |
| `Snippet batch` | When registry content changes | Manifest path and packages submitted |

A PR must have one `type:*`, one `difficulty:*` and at least one `area:*` label. A PR that changes registry content must have `type:snippet`; a `type:snippet` PR must change registry content.

Do not hide a follow-up. Every deferred item, caveat or non-blocking review point is either resolved in the PR or listed as an issue under `Follow-ups`. A follow-up that exists only in prose is a review failure. Architecture and workflow PRs also keep `docs/scope.md`, the owning design documents and the README consistent with the change.

The submitter may be an AI agent. Its PR body ends with the Law 5 attribution line. The template includes a replaceable example; never leave a placeholder or invent a model identifier. The final line is not repository documentation and must not be copied into source files.

## Required checks

| Check | Verifies |
| --- | --- |
| `CI / docs` | Markdown lint, relative links and anchors, open-question tracking and workflow-script tests |
| `CI / rust` | Rust 1.100.1 formatting, Clippy and tests |
| `PR Gate / policy` | Mandatory labels, linked issues, PR sections, follow-ups, snippet batches and frontier review |
| `Issue Gate / policy` | Issue labels, milestone and `status:needs-triage` |

The PR Gate runs from the default branch through `pull_request_target` and reads the PR head through the API. A PR cannot weaken the gate that reviews it by editing `.github` in the same change. The Issue Gate uses the `issues` event and can add or remove only `status:needs-triage`.

CI runs the PR head, so its definitions are themselves code under review; a PR that changes `.github` still needs a frontier approval. Because a PR-defined workflow can shadow a required check name, the base-revision PR Gate is the approval gate, and hardening which workflow defines required checks is a CI/CD decision in [#1](https://github.com/SharurTrading/flatcode-rs/issues/1) and the branch-protection follow-up [#2](https://github.com/SharurTrading/flatcode-rs/issues/2). Branch protection is the enforcement point for required checks. Until it is enabled, the maintainer is responsible for not merging a PR whose required checks did not pass. The bootstrap commit was pushed directly at maintainer direction and does not count as approval.

## Frontier review

Changes to architecture, workflow and registry content need a recorded review by a frontier reviewer at Astra 6.3 or better. The trigger is a PR with `type:architecture`, `type:workflow` or `type:snippet`, or a change to any of these paths:

- `README.md`
- `AGENTS.md`
- `.github/**`
- `docs/design/**`
- `docs/scope.md`
- `docs/workflow.md`
- `registry/**`

The frontier reviewer reads the linked issue, the PR, the changed design and the [frontier review checklist](../.github/REVIEW_CHECKLIST.md). The verdict is a PR comment in this exact shape; the example names the minimum reviewer version, and any later accepted frontier model is valid:

```text
<!-- flatcode:frontier-review -->
Reviewer: GPT 6.3 Astra
Verdict: Approved
Reviewed commit: <40-character commit SHA>
Scope: <what was reviewed>
Findings: <blocking and non-blocking findings, with issue links; "None" when clear>
Agent: <reviewer agent name>; Model: GPT 6.3 Astra; Thinking: <level>
```

`Approved` is the only approving verdict. A conditional approval is not an approval. The `Reviewed commit` must equal the PR head commit. `Reviewer` and the attribution `Model` must name the same exact accepted frontier model. The minimum is Astra 6.3; later Astra versions qualify automatically, and another model family can be added to `review.reviewer.accepted_models` in `.github/workflow-policy.json` by a reviewed policy change. The final line is the Law 5 attribution; omit the thinking or effort field or use `Effort:` when the harness exposes one, and never invent a model identifier.

The maintainer records the review comment and applies `review:astra-approved` only after the review approves the current commit. The PR Gate requires:

1. the `review:astra-approved` label applied by a configured maintainer, checked from the label event;
2. a review record comment by a configured maintainer, containing the marker, an accepted reviewer at Astra 6.3 or better, `Verdict: Approved`, the current head commit, `Scope`, `Findings` (issue links or `None`), matching `Reviewer` and attribution `Model`, and the Law 5 attribution;
3. a full 40-character commit SHA in `Reviewed commit`.

The configured maintainers are listed in `.github/workflow-policy.json`; currently this is `BurnOutTrader`. A new commit makes the old approval stale: the label alone never passes the gate. The gate fails when the review label or review comment was posted by someone other than a configured maintainer, when the record uses an unaccepted reviewer, when `Reviewer` and `Model` disagree, when the record names a different commit or verdict, when `Scope` or `Findings` is missing, or when findings do not link issues. The maintainer removes or replaces the label if a later state invalidates it.

The M1 baseline was pushed directly before this PR process existed. Its review is tracked by [the first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1), using the same record fields and Law 5 attribution. The maintainer applies the approval label to that issue only after the review; the issue stays open until M1 is complete. The Issue Gate does not validate baseline approval records; this is a manual maintainer step, and the first issue asks the frontier reviewer to decide whether the baseline approval should be gate-enforced.

## Snippet batches

A snippet batch enters through a PR containing:

- one or more packages under `registry/<language>/...`;
- at least one batch manifest under `registry/batches/<batch-id>.toml`.

The PR adds `type:snippet`, one `difficulty:*` label and at least `area:registry`, links the batch issue and requests frontier review. The PR Gate enforces `area:registry` for a snippet PR. The full manifest format and minimum package structure are in [the snippet batch guide](../registry/batches/README.md).

The PR Gate validates that:

- a changed manifest's file name matches its `id`;
- `schema` is supported, packages have unique snippet IDs, exact versions and safe paths under `registry/`;
- every listed package has `manifest.toml`, `implementation/`, `validation/` and at least one file under `evidence/registry/`; the gate checks structural presence, while receipt contents and scope are reviewed by the frontier reviewer and will be schema-checked when the engine exists;
- every changed package file belongs to a listed package;
- every changed package file is covered by a changed batch manifest; the registry, language and batch README files are exempt, and `registry/batches/` contains only batch manifests and its README;
- the PR has `type:snippet` when it changes registry content.

The batch review checks the package claims, validators, benchmarks, protected specification, versioning, provenance and evidence. The PR Gate is structural at this stage: the engine, registry CI/CD execution and validator runs are not implemented. [The first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1) asks the frontier reviewer to confirm how registry CI/CD executes snippet validators and benchmarks, and how these gates evolve as the engine lands.

## Registry CI/CD and consumer choice

The repository is intended to validate and benchmark submitted snippets and publish scoped registry-stage receipts. A consuming project has a choice:

- **Trust the evidence.** It may accept registry-stage receipts for the pinned package, inputs, environment and profile, under its own trust policy and within the recorded scope.
- **Import what it wants.** It may import the validation, tests and benchmarks it wants and run them in its own CI/CD, producing its own evidence.

Neither path is forced. Registry-stage evidence never discharges a project's instantiation, composition, project-stage or target-environment obligations. Imported tests and benchmarks remain protected snippet content; rewriting them is a new snippet version or variant, not configuration. The design is in [verification](design/verification.md#registry-cicd-and-downstream-evidence-reuse) and [performance](design/performance.md#registry-benchmarks-and-reuse).

## Scope and follow-ups

The M1 scope and definition of done are in [scope](scope.md). The milestone is the scope boundary. Add a new item only through an issue; do not silently expand or shrink M1 in a PR.

Follow-ups are issues. This includes a review finding that does not block the current PR, a design question that needs a later decision, a branch-protection change or a small-model experiment worth running. An issue in the M1 milestone blocks M1 completion until it is closed or explicitly moved out by a maintainer decision.

## Bootstrap status

The initial workflow, labels, templates, scripts and policy were pushed directly to `main` at maintainer direction. The PR Gate and Issue Gate are designed to run on later changes; branch protection is not enabled yet. [The follow-up issue](https://github.com/SharurTrading/flatcode-rs/issues/2) for enabling it and requiring `CI / docs`, `CI / rust` and `PR Gate / policy` is in the M1 milestone. [The first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1) collects the draft scope, goals, CI/CD, architecture decisions and small-model experiment ideas for the frontier reviewer to finalise.

## Related documents

- [Documentation hub](README.md)
- [Scope and M1](scope.md)
- [Design documents](design/README.md)
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md)
- [Snippet batches](../registry/batches/README.md)
- [Verification](design/verification.md)
- [Provenance and storage](design/provenance.md)
- [Repository README](../README.md)
- [AGENTS.md](../AGENTS.md) — repository law

# Repository workflow

> How Flatcode turns issues, pull requests, CI checks and frontier review into reviewed, traceable changes.

[Law 7](../AGENTS.md#law-7--issue-and-review-workflow-wf-github) governs the process. The [policy](../.github/workflow-policy.json) lists allowed values and the [review checklist](../.github/REVIEW_CHECKLIST.md) covers the judgments that need a reviewer.

1. **Track the work.** Use an [issue form](../.github/ISSUE_TEMPLATE), describe one deliverable, add labels and a milestone and link the owning design. Give each follow-up its own issue.
2. **Check the change.** Through the Rust MVP, work on `main`, reference the issue in the commit and run `./check` before pushing.
3. **Review the commit.** Request [frontier review](#frontier-review) where required. Fix blockers, rerun checks and renew approval whenever the commit changes.

## Direct pushes through MVP

Use Git, Node 22 with npm, Python 3.12 and rustup. [The toolchain file](../rust-toolchain.toml) selects Rust 1.100.1, rustfmt and Clippy. Run `./check` for everything, or `./check docs` and `./check rust` while iterating.

Install the [pre-push hook](../.github/scripts/pre-push) once per clone. If you already use a hook, call this one from it with the push input.

```sh
hook=$(git rev-parse --git-path hooks/pre-push)
test -e "$hook" || install -m 755 .github/scripts/pre-push "$hook"
```

The hook runs `./check` in a temporary worktree at the commit going to `main`. A failure stops that push. This is local feedback only. The [maintainer decision](https://github.com/SharurTrading/flatcode-rs/issues/1#issuecomment-7835669614) keeps hosted builds off direct pushes.

For a hosted run, use [Run workflow](https://github.com/SharurTrading/flatcode-rs/actions/workflows/ci.yml) or `gh workflow run ci.yml --ref main`. PR and issue checks still run automatically and can use Actions minutes. If quota runs out, continue local work and report hosted checks as unverified.

## Issues

The Issue Gate is designed to check labels and milestone. It sets `status:needs-triage` on an incomplete open issue and clears it when corrected. Reviewers check [Law 5 attribution](../AGENTS.md#law-5--agent-attribution-attr-agents) on AI-authored bodies. The maintainer checks the one-time baseline record manually.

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

Choose all affected areas from the [policy](../.github/workflow-policy.json). Keep the same metadata for small changes. Use `priority:p0` for blockers, `priority:p1` for milestone requirements and `priority:p2` for refinements or research. Difficulty runs from a bounded edit through a single mechanism to cross-cutting work.

Request review with `review:astra-requested`. Only a configured maintainer applies `review:astra-approved` after an approving record for the current commit.

## Pull requests

When opening a PR, complete the [template](../.github/PULL_REQUEST_TEMPLATE.md), resolve conversations and verify every required check on the current revision. A failed, skipped, timed-out or unavailable required check blocks merge.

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
| `CI / docs` | Markdown lint, relative links and anchors, presence of an issue URL per open-question section and workflow-script tests |
| `CI / rust` | Workspace formatting, pedantic Clippy on all targets and features with warnings denied, tests, doctests and warning-free rustdoc. Cargo uses locked dependencies. |
| `PR Gate / policy` | Mandatory labels, linked issues, PR sections, follow-ups, snippet batches and frontier review |
| `Issue Gate / policy` | Issue labels, milestone and `status:needs-triage` |

### After MVP, before enabling enforcement

The PR Gate reads candidate data from the API under the default branch workflow. Its [trigger context](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request_target) alone does not establish a result on the PR head. CI currently uses PR-controlled definitions. [#2](https://github.com/SharurTrading/flatcode-rs/issues/2) requires a real PR to demonstrate all of the following before enforcement.

- Use protected definitions, scripts, configurations and pinned tools. Run candidate code in isolation without secrets, signing credentials or write access. Keep privileged policy evaluation separate.
- Require a trusted workflow identity or a [dedicated check producer](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets#require-status-checks-to-pass-before-merging). Verify the workflow revision, producer, PR, base and tested head. Reject a lookalike job name or stale result.
- Recheck complete changes, including both sides of renames, and live issue, label and review state before merge. Incomplete inputs block the decision. Require the latest unambiguous maintainer verdict for the head and a later maintainer approval label. Verify each finding links a real issue.
- Verify docs, Rust and policy failures and recovery. Include doctests, warning-free rustdoc and dependency checks in the trusted Rust definition. Confirm the check names shown by GitHub.

Require an up-to-date PR, all three trusted results and resolved conversations. Block direct pushes, force pushes and deletion. Allow no bypass, including admins. A bypass never supplies approval.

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

Record either `Approved` or `Changes requested`. Only `Approved` permits an approval label. The `Reviewed commit` must equal the PR head commit. `Reviewer` and the attribution `Model` must name the same exact accepted frontier model. Astra 6.3 is the minimum. A reviewed policy change can admit an additional qualifying family through `review.reviewer.accepted_models`. No entry may lower the minimum. Use the exact exposed identifier on both lines. Include `Thinking` or `Effort` when known. Without a model identifier, report the gap and do not post.

The [configured maintainer](../.github/workflow-policy.json), currently `BurnOutTrader`, posts or relays the record and applies the approval label only after approval. Verify both the comment author and the actor on the label event. Remove stale approval when the head changes. The PR Gate checks for a matching record. Until [#2](https://github.com/SharurTrading/flatcode-rs/issues/2) is verified, also check record order, issue targets and current state manually.

Use the same fields and approval rule on [#1](https://github.com/SharurTrading/flatcode-rs/issues/1) for M1. The Issue Gate checks metadata only. A direct push confers no approval. Keep the baseline issue open until the [definition of done](scope.md#definition-of-done) is met.

## Snippet batches

Submit the [batch manifest and packages](../registry/batches/README.md) in one PR. List all changed manifests and packages in the template. Use `type:snippet` and include `area:registry`. The bootstrap gate checks structure only. Until [#2](https://github.com/SharurTrading/flatcode-rs/issues/2) covers these cases, reviewers must also check the change list by hand. Verify distinct, non-overlapping package paths below each language, exact versions, regular files and complete coverage of changed packages. Missing evidence blocks acceptance.

## Registry CI/CD and consumer choice

Before publication, check the two-way guarantee and validator mapping. Run protected checks and applicable benchmarks against the same bindings in isolated workers. The deterministic engine produces [scoped receipts](design/provenance.md#evidence-records). Include them before independent frontier review of the final head. Publish only the reviewed, attested package. This [post-M1 pipeline](https://github.com/SharurTrading/flatcode-rs/issues/4) does not exist yet.

Consumers can [trust matching receipts or import and run protected checks](design/verification.md#registry-cicd-and-downstream-evidence-reuse) per obligation. Both paths leave instantiation, composition, project acceptance and target budgets with the consumer.

## Scope and follow-ups

The [milestone](scope.md#scope-control) defines the boundary. A maintainer records scope changes in issues. Keep decisions with their owning designs and link outstanding work from the review.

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

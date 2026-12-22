# Repository workflow

> Work from an issue, check the commit locally and record the review.

[Law 7](../AGENTS.md#law-7--issue-and-review-workflow-wf-github) governs the process. The [policy](../.github/workflow-policy.json) lists allowed values and the [review checklist](../.github/REVIEW_CHECKLIST.md) covers the judgments that need a reviewer.

1. **Track one deliverable.** Use an [issue form](../.github/ISSUE_TEMPLATE). Name the outcome, how to check it and the owning design. Add labels and a milestone. Give each follow-up its own issue.
2. **Check the change.** Work on `main` through the Rust MVP. Reference the issue in the commit and run `./check` before pushing. Use a [batch PR](#snippet-batches) for registry publication.
3. **Review the commit.** Request [frontier review](#frontier-review) where required. Fix blockers, rerun checks and renew approval after any commit change.

## Direct pushes through MVP

Use Git, Node 22 with npm, Python 3.12 and rustup. [The toolchain file](../rust-toolchain.toml) selects Rust 1.100.1, rustfmt and Clippy. Run `./check` for everything, or `./check docs` and `./check rust` while iterating.

For catalog maintenance, install `cargo install --path . --locked --bin flatcode-dev` and run `flatcode-dev --help all`. The agent command only exports code.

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

Use `type:snippet` and `area:registry` for registry content. The type must match the change. Resolve every finding or link its issue under `Follow-ups`. Keep scope, design and README consistent. AI authors replace the template attribution with the exact [Law 5](../AGENTS.md#law-5--agent-attribution-attr-agents) line.

## Required checks

| Check | Verifies |
| --- | --- |
| `CI / docs` | Markdown lint, relative links and anchors, presence of an issue URL per open-question section and workflow-script tests |
| `CI / rust` | Workspace formatting, pedantic Clippy on all targets and features with warnings denied, tests, doctests and warning-free rustdoc. Cargo uses locked dependencies. |
| `PR Gate / policy` | Mandatory labels, linked issues, PR sections, follow-ups, snippet batches and frontier review |
| `Issue Gate / policy` | Issue labels, milestone and `status:needs-triage` |

### After MVP, before enabling enforcement

The [PR Gate trigger](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request_target) runs against the base. PR CI uses candidate definitions. A job name alone cannot establish which revision or producer ran the check.

After MVP, demonstrate rejection and recovery on a real PR under [#2](https://github.com/SharurTrading/flatcode-rs/issues/2) before enabling enforcement.

- Use protected definitions, scripts, configuration and pinned tools. Isolate candidate code from secrets and write access. Run privileged policy checks separately.
- Verify the trusted producer, workflow revision, PR, base and tested head. Reject stale results and lookalike jobs. Exercise docs, Rust, doctests, rustdoc, dependencies and both gates.
- Recheck the full diff including renames, issue links, package coverage and live metadata. Require the latest verdict on the commit and a later maintainer approval label. Incomplete inputs block merge.

Require an up-to-date PR, all three trusted results and resolved conversations. Block direct and force pushes, deletion and bypasses including admins once enforcement starts.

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

Submit the [batch manifest and packages](design/snippets.md#registry-publication) in one PR. List all changed manifests and packages in the template. Use `type:snippet` and include `area:registry`. The bootstrap gate checks structure only. Until [#2](https://github.com/SharurTrading/flatcode-rs/issues/2) covers these cases, reviewers must also check the change list by hand. Verify distinct, non-overlapping package paths below each language, exact versions, regular files and complete coverage of changed packages. Missing evidence blocks acceptance.

## Registry CI/CD and consumer choice

Before publication, check the two-way guarantee and validator mapping. Run protected checks and applicable benchmarks against the same bindings in isolated workers. The deterministic engine produces [scoped receipts](design/provenance.md#evidence-records). Include them before independent frontier review of the final head. Publish only the reviewed, attested package. The [hosted publication pipeline](https://github.com/SharurTrading/flatcode-rs/issues/4) is still pending.

Consumers can [trust matching receipts or import and run protected checks](design/verification.md#registry-cicd-and-downstream-evidence-reuse) per obligation. Both paths leave instantiation, composition, project acceptance and target budgets with the consumer.

For a catalog module, build the producer from the clean revision under review. The producer runs the complete suite without the development cache. The revision is a producer declaration that the reviewer must check against the source and build.

```sh
flatcode-dev registry candidate data.page_range pages.json --revision "$(git rev-parse HEAD)"
ssh-keygen -Y sign -f "$PRODUCER_KEY" -n flatcode-registry-producer-v1 pages.json
mv pages.json.sig pages.json.producer.sig
```

After independently reviewing the commit, checks and exact receipt, the reviewer signs the same bytes on their own machine. Keep the [frontier review record](#frontier-review) separate.

```sh
ssh-keygen -Y sign -f "$REVIEWER_KEY" -n flatcode-registry-reviewer-v1 pages.json
mv pages.json.sig pages.json.reviewer.sig
```

Distribute the receipt and both signatures together. The trusted builder embeds distinct Ed25519 **public** key lines in the consumer binary via `FLATCODE_REGISTRY_PRODUCER_KEY` and `FLATCODE_REGISTRY_REVIEWER_KEY` at compile time. Set `FLATCODE_REVOKED_RECEIPTS` to the whitespace-separated SHA-256 digests of withdrawn files. Distribute a new trusted binary for key rotations or withdrawals. Existing offline copies retain their embedded policy. Never use keys supplied by the consuming project. Verification uses `/usr/bin/ssh-keygen`.

## Scope and follow-ups

The [milestone](scope.md#scope-control) defines the boundary. A maintainer records scope changes in issues. Keep decisions with their owning designs and link outstanding work from the review.

## Related documents

- [Documentation hub](README.md)
- [Scope and M1](scope.md)
- [Design documents](design/README.md)
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md)
- [Snippet batches](design/snippets.md#registry-publication)
- [Verification](design/verification.md)
- [Provenance and storage](design/provenance.md)
- [Repository README](../README.md)
- [AGENTS.md](../AGENTS.md) — repository law

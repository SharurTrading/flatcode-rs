# Frontier review checklist

> What a frontier reviewer at Astra 6.3 or better checks before an approval is recorded.

The review process is in [docs/workflow.md](../docs/workflow.md#frontier-review). This checklist applies the repository laws and the M1 scope to architecture, workflow and snippet-batch changes. It is a guide for the recorded verdict, not a replacement for reading the change.

## For every review

- State the reviewed commit; an approval applies only to that commit.
- State a verdict: `Approved` or `Changes requested`. A conditional approval is not an approval.
- Blocking findings must be fixed before merge.
- Every non-blocking follow-up is an existing issue and is linked in the review record. A caveat, "future work" or hidden issue in prose is not acceptable.
- Check the linked issue and PR labels, required sections and follow-up list against [the workflow](../docs/workflow.md).
- Check the AI attribution line; do not accept a missing or invented model identifier.

## Architecture and scope

- Scope is explicit: what is in M1, what is out, and what is deferred as an issue.
- Every in-scope capability has an owning design document.
- Open questions are resolved in the owning design or explicitly moved out of M1 with a recorded decision.
- The design follows Law 2, Law 3 and the language posture.
- New decisions do not silently contradict existing design documents or the main README.
- Evidence and trust claims are scoped; "proven", "passed" and "unverified" remain distinct.
- The proposed workflow, gates and review record cannot be bypassed by the change they govern.

## Snippet batches

- The batch manifest is present, valid and lists every changed package.
- Each package has the required minimum structure, and the package content matches its manifest and contracts.
- Every claimed guarantee has executable validation and an evidence receipt; every required check establishes a declared guarantee.
- Validators, tests and benchmark sources are protected; the implementation or a caller has not weakened them.
- Versions are exact; lock and evidence inputs are pinned; no mutable snippet reference is accepted.
- Benchmark claims state environment, workload and profile; target-environment obligations are not hidden.
- Required documentation and examples are present and treated as validation.
- The package digest covers implementation, documentation, contracts, validators, benchmarks, slots, generator content and registry-stage receipts.
- Consumer reuse is optional: the record says what a consumer can trust or import, and which obligations remain project-owned.
- No follow-up is buried in a PR comment or body. Every one is an issue.

## Workflow, CI/CD and governance

- Labels, issue links, required sections and evidence are complete.
- Review records name the reviewer, verdict, full commit, scope and findings; the approval label is applied by a configured maintainer only after an approving review. The PR Gate checks the label event actor and the record author.
- Gates are not weakened, skipped or redirected by the change.
- A new gate has a failure mode that blocks the claim it governs; a timeout, missing input or unavailable tool is not a pass.
- Branch protection and required-check settings match the documented workflow; enforcement is tracked in [#2](https://github.com/SharurTrading/flatcode-rs/issues/2).
- Snippet-batch validation fails closed: a missing manifest, package, evidence file or review record blocks. The structural gate confirms an evidence file exists; the reviewer checks the receipt's content and scope.

## Review record

Post the verdict as a PR comment (or, for the M1 baseline, on [the first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1)) in this shape:

```text
<!-- flatcode:frontier-review -->
Reviewer: GPT 6.3 Astra
Verdict: Approved
Reviewed commit: <40-character commit SHA>
Scope: <what was reviewed>
Findings: <blocking findings and issues; "None" when clear>
Agent: <reviewer agent name>; Model: GPT 6.3 Astra; Thinking: <level>
```

The last line is the Law 5 attribution. If the harness does not expose a thinking or effort level, use `Effort:` or omit the level field as the law requires. Do not invent a model identifier.

The minimum frontier reviewer is Astra 6.3; later accepted frontier models qualify. Use the exact model identifier in both `Reviewer` and the attribution `Model`; they must match.

The maintainer posts or relays the record and applies `review:astra-approved`. The PR Gate requires both the label and a matching record for the current commit, with an accepted reviewer, `Scope` and `Findings` present and findings linked to issues; a later commit invalidates the approval. The baseline review on the first M1 issue is a manual maintainer step, not validated by the Issue Gate.

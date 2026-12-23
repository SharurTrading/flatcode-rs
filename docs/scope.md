# Scope and M1

> What we are building first, how we will judge it and when to revisit the design.

[M1](https://github.com/SharurTrading/flatcode-rs/milestone/1) settles the design and workflow. The [Rust MVP](#rust-mvp) tests them with a real application. The [quick start](../README.md#quick-start) generates an application from a blueprint. The [desktop demo](../examples/job_desktop/) exercises the shared service. Publication and model comparisons have separate acceptance criteria.

## The goals

Measure the [three product goals](../README.md#what-we-are-trying-to-achieve) on the same tasks. Compare correctness, readability and ease of maintenance at a comparable cost per accepted change. Count input and output tokens, including retries. For [shared validation](design/verification.md#registry-cicd-and-downstream-evidence-reuse), separate avoided duplicate work from deliberate reruns and checks the consuming project still owns.

## Rust MVP

The [blueprint](design/architecture-model.md#blueprint-vocabulary) is the starting point. The architect specifies the design and acceptance conditions. Flatcode resolves dependencies and generates Rust with tests. A coding agent implements the business rules. A [tool specialist](design/development-lifecycle.md#train-tool-selection) can retrieve assignments and interfaces as the catalog grows.

The [proof of concept](proof-of-concept.md) reports what we measured. The original pilot below sets broader targets for publication, the job runner and repeated comparisons.

For maintenance, the architect can [trace a rule through the project](design/architecture-model.md#navigate-a-generated-project) before delegating an edit. Evaluate [small decision models](design/specialist.md#experiment-with-a-decision-model) as optional clients of the same tools.

Can a small local model produce better-tested, more maintainable Rust within the same development budget? Start with a job list, add a worker, then reuse the backend in a service and an egui app. Track progress on [#4](https://github.com/SharurTrading/flatcode-rs/issues/4) after [M1 closeout](#definition-of-done).

**About 2,000 validated Rust snippets** is the planning estimate for that coverage. Run the first comparison while the library is small. Use its failures to decide what to build next.

### First working change

Show a reader the generated Rust and the checks that establish why 13 jobs at six per page give two full pages.

1. **Inspect a local fixture.** Read one pinned `numeric.floor_div` package through the [typed API](design/semantic-editing.md#what-the-pilot-api-returns). Return the contract and required checks. Reject an unknown pin, an unchecked guarantee, an unrelated required check or a changed protected input.
2. **Preview the binding.** Render [`full_pages_for_items(item_count, page_size)`](design/semantic-editing.md#example), docs, examples and tests together. Show the caller’s obligation to reject zero. Reject name collisions. If the goal is to display every job, the architect must choose a different contract.
3. **Verify in isolation.** Compile the emitted Rust. Require [proof and property checks](design/snippets.md#how-much-validation-is-enough) for both quotient bounds. Report the result at [each stage](design/verification.md#evidence-and-obligations). An unavailable prover returns `Unsupported` and blocks the claim.
4. **Commit and replay.** Save source, binding, lock and evidence together. Rebuild with the same pinned inputs, then change a binding and identify stale results. A failed check or a changed base must leave the accepted project untouched.

Start with the contract and check mapping in the [domain](../src/domain/README.md). Test inspection with an in-memory package in the [application](../src/application/README.md). Add [adapters](../src/adapters/README.md) for files, Rust, verification and Git as each step needs them. The demo needs no model, search index or published package.

### Finish the pilot

| Build next | Demonstration |
| --- | --- |
| [Publish one package](workflow.md#registry-cicd-and-consumer-choice) | Run protected checks in isolation. Verify the seal, trusted producer’s attestation and independent batch review before publication. Reuse matching receipts in one checkout and rerun checks in another. Reject stale or altered receipts. |
| [Find compatible parts](design/snippets.md#how-an-agent-searches) | Resolve a request by ID, ordinary wording and target slot. Explain a missing choice and reject a blocking sender at a nonblocking boundary. Compare a rebuilt index with an incremental update. |
| [Assemble the runner](design/architecture-model.md#the-job-runner) | Compose the store, scheduler, bounded queue and one supervised worker. Reject unauthorized state writes. Keep scheduling disabled until the eligibility slot is filled. |
| [Hand off one rule](design/development-lifecycle.md#how-to-brief-the-architect) | Preview business names, ownership and failure cases. Fill `is_due` with the initial rule and verify the five pilot scenarios. Save this working baseline. |
| [Connect a local model](../src/application/context/README.md) | Use a small trial harness to send the slot, contract and examples. Return diagnostics for repairs. Record calls, tokens and elapsed time. Reject edits to protected tests. |
| [Compare local models](design/evaluation.md#first-measurable-slice) | Run two models on the page binding and rule change, three times each with and without Flatcode. Score all 24 runs, including failures and repairs. Have a reader locate the rule and its failure test without knowing the condition. |

After the first demo, package publication and runner development can proceed independently. Use fixtures for development and label rehearsals separately. Only [reviewed releases](workflow.md#snippet-batches) count as published.

For the scheduling change, start each pair from identical copies of the working baseline. Keep the new rule and reference answers out of examples. Give both runs the same business request and budget.

**Before expanding**, apply the [quality and cost criteria](design/evaluation.md#decide-what-to-change) to each model. If the comparison falls short, diagnose one failure, change one thing and rerun on fresh cases.

### Beyond the pilot

1. **Expose the backend.** Run the [same job runner](design/architecture-model.md#egui-and-backend-architectures) as a service with typed commands, replies and snapshots. Reuse its tests unchanged.
2. **Add the egui client.** Compose navigation, forms, lists and progress views. Keep job state in the backend. Exercise cancellation with a stalled worker.
3. **Test maintenance.** Give a local model an unseen change across the UI and backend. Repeat the [acceptance and readability checks](design/evaluation.md#decide-what-to-change). Record custom code and any edits the scaffold forced outside the intended change.
4. **Grow from observed gaps.** Add shared Rust types, collections, error handling and state transitions in [reviewable batches](design/snippets.md#registry-growth). Measure [catalog search](design/evaluation.md#testing-catalog-search) as the library grows. Score changes to [Flatcode itself](design/evaluation.md#use-flatcode-on-itself) separately.

### Application acceptance cases

Use the first five rows for the pilot and all eight for the MVP. Before building each area, an independent author fixes the inputs and expected results. Keep held-out changes private. Count a row once when every check in it passes. Keep unrun rows in the total.

| Area | Observable outcome |
| --- | --- |
| Job list | Count complete pages for empty, exact and partial lists. Reject zero page size before division. |
| Runner | Observe the worker with a controlled clock. No job starts early. Eligible work can start at and after the boundary. |
| Runner | Deliver accepted jobs in order. A full queue leaves work pending. A closed queue returns a typed failure. |
| Runner | Cancel a queued job, then release the worker. The job never starts. Duplicate dispatch cannot start a job twice. |
| Runner | Surface worker failure. Stop intake with a full queue, account for every outstanding job and join the worker. |
| Service | Submit a job and match acceptance, progress and final outcome by ID. Reject a late update to a finished job. |
| egui | With the worker paused and the queue full, navigate and edit a form. A submission shows pending or rejected while input remains usable. |
| Integration | Submit from the UI and observe completion. Then pause the worker and fill the queue. Confirm cancellation before resuming. The job never starts and a stale snapshot cannot undo the displayed cancellation. Request shutdown at capacity and account for every job. |

Test real interactions even when each part passes alone. Add a [benchmark](design/performance.md#performance-requirements-and-policies) when a decision depends on a measurement. Set the workload, hardware and budget before measuring a performance promise.

### Counting coverage

Count a distinct published capability once when its pinned version has current required evidence and independent approval. A reusable composition can count if it has its own contract and interaction checks. Renames, bindings, versions and sync/async variants of one capability do not multiply the count.

Report accepted cases and the subset solved entirely by composition against the same list. Record the custom code each case needed. Report model trials separately. Revisit 2,000 after the pilot and again after the first integrated app using gaps, review cost and validation work saved.

**MVP demonstration.** Rebuild from a clean checkout with pinned inputs. Pass all eight cases across the application and run the shared backend checks through both entry points. Show both ways to use published evidence and an independently accepted change spanning the UI and backend. Include the model comparison and [current evidence for each release claim](design/development-lifecycle.md#completeness-gates).

## Product scope

Keep the [engine design](design/README.md) broader than the pilot. Build the smallest path that meets the current claim. Add another pattern when a task exposes a repeated gap. Revisit a boundary when a business change repeatedly crosses it. Fix misleading names or missing context before adding more agent roles.

The egui target is an application built with Flatcode. Flatcode’s own GUI, parallel agents, a production specialist service, distributed execution, additional languages and a hosted registry service remain outside the pilot. The core must work without an inference provider. [Hosted repository enforcement](https://github.com/SharurTrading/flatcode-rs/issues/2) follows the MVP.

## M1 scope

Settle the [ten designs](design/README.md), including [shapes and execution modes](https://github.com/SharurTrading/flatcode-rs/issues/5), the evidence model and the pilot above. Check issue metadata and review records on GitHub. Exercise the [workflow](workflow.md) locally. Implementation, publication and model results belong to the Rust MVP.

## Definition of done

- [ ] Each design question has a decision in its owning document. Every remaining follow-up has a labeled issue and milestone.
- [ ] The exact baseline passes `./check` locally, including documentation, workflow tests, Rust formatting, Clippy, tests and rustdoc.
- [ ] A frontier reviewer at Astra 6.3 or better approves the final baseline commit containing the designs and workflow. The maintainer verifies the record on [#1](https://github.com/SharurTrading/flatcode-rs/issues/1) and applies `review:astra-approved`.
- [ ] All M1 issues are closed. Close the baseline issue last.

## Scope control

The maintainer records scope changes in an issue and keeps this page in sync. The [decision on #1](https://github.com/SharurTrading/flatcode-rs/issues/1#issuecomment-7835669614) allows [direct pushes through MVP](workflow.md#direct-pushes-through-mvp). [Hosted enforcement and branch protection](https://github.com/SharurTrading/flatcode-rs/issues/2) follow the MVP. The [handoff](https://github.com/SharurTrading/flatcode-rs/issues/6) coordinates review under [Law 7](../AGENTS.md#law-7--issue-and-review-workflow-wf-github).

## Related documents

- [Documentation hub](README.md)
- [Repository workflow](workflow.md)
- [Design documents](design/README.md)
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md)
- [Repository README](../README.md)
- [AGENTS.md](../AGENTS.md) — repository law

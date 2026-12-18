# Scope and M1

> What we are building first, how we will judge it and when to revisit the design.

[M1](https://github.com/SharurTrading/flatcode-rs/milestone/1) settles the design and workflow. The [Rust MVP](#rust-mvp) tests them with a real application. Today the repository contains a CLI scaffold and the designs.

## The goals

Measure the [three product goals](../README.md#what-we-are-trying-to-achieve) on the same tasks. Count all generated tokens per independently accepted change, including retries. Compare correctness, architecture, idioms and readability under the same criteria. For [shared validation](design/verification.md#registry-cicd-and-downstream-evidence-reuse), separate avoided duplicate work from deliberate reruns and checks the consuming project still owns.

## Rust MVP

The [working estimate](https://github.com/SharurTrading/flatcode-rs/issues/4) is **about 2,000 validated Rust snippets** for egui and backend architectures. The job runner is the first experiment. Use it to test the engine and real local models while the library is still small. Use the typed engine API directly. Keep Rust syntax, Cargo and verifier details in adapters.

### First working change

1. **Inspect.** Load one pinned `numeric.floor_div` package. Reject a missing check, an unchecked guarantee or a changed protected input.
2. **Bind.** Preview `full_pages_for_items(item_count, page_size)` for the job list. Show the bound docs, examples, caller obligations and tests before writing.
3. **Verify.** Generate and validate in isolation. Require [proof and property checks](design/snippets.md#how-much-validation-is-enough) for both quotient bounds. Test the positive page size requirement at the caller and the result for a partial page. A failed check leaves the accepted source and records unchanged.
4. **Replay.** Commit the verified change with its pin and evidence. Rebuild from a fresh checkout. Change a binding and show which evidence must be renewed.

A local fixture can exercise this loop. Before counting a published package, demonstrate [batch review](../registry/batches/README.md), isolated execution, producer attestation, immutable publication and consumer replay through both trust and rerun.

### Finish the pilot

| Deliverable | Acceptance |
| --- | --- |
| Package pipeline | Accept one immutable, independently reviewed Rust package. Show both consumer paths and reject tampered or stale evidence. |
| [Job runner](design/architecture-model.md#the-job-runner) | One process, one scheduler, bounded messages and a supervised worker. Verify state ownership, actual start times, typed failures, cancellation and shutdown under pressure. |
| [Model change](design/evaluation.md#first-measurable-slice) | A real local model changes the eligibility rule in its assigned slot. Independent checks pass. A reader can explain the behavior and find the rule and its failure test. |
| Decision to expand | Report accepted cases and cases solved entirely by composition against the same fixed list. Include custom logic, failures, cost and reader errors. Apply the [trial criteria](design/evaluation.md#first-measurable-slice) before expanding. |

### Beyond the pilot

Build from the [same job runner](design/architecture-model.md#egui-and-backend-architectures). Keep a fixed set of acceptance cases for each area so missing coverage stays visible.

| Area | What the MVP must demonstrate |
| --- | --- |
| Shared Rust | Reuse types, collections, errors and state transitions under business names. Validate each binding. |
| Backend architectures | Run a supervised service with bounded work, typed commands and replies, failure reporting, cancellation and orderly shutdown. |
| egui | Compose navigation, forms, lists and progress views. Keep input responsive while work is slow or the queue is full. |
| Integration | Exercise a job from submission to completion or cancellation. A stale update cannot undo the outcome. The same scheduler passes its independent tests with and without the UI. |

Have a local model make an unseen change that touches both the UI and backend. Apply the [same acceptance and readability measures](design/evaluation.md#decide-what-to-change). Record the code it had to write and where it had to work around the scaffold.

### Counting coverage

Count a distinct published capability once when its pinned version has current required evidence and independent approval. A reusable composition can count if it has its own contract and interaction checks. Renames, bindings, versions and sync/async variants of one capability do not multiply the count.

Report accepted cases and cases solved entirely by composition against each area’s fixed list. Record what still needs custom work. Revisit 2,000 after the pilot and again after the first integrated app. Use recurring gaps and the cost of authoring, reviewing and rerunning checks to adjust the estimate. Meeting the count alone cannot satisfy a failing case.

## Product scope

Keep the [engine design](design/README.md) broader than the pilot. Build the smallest path that meets the current claim. Add another pattern when a task exposes a repeated gap. Revisit a boundary when a business change repeatedly crosses it. Fix misleading names or missing context before adding more agent roles.

The egui target is an application built with Flatcode. Flatcode’s own GUI, parallel agents, a trained specialist, distributed execution, additional languages and a hosted registry service remain outside the pilot. The core must work without an inference provider. [Hosted repository enforcement](https://github.com/SharurTrading/flatcode-rs/issues/2) follows the MVP.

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

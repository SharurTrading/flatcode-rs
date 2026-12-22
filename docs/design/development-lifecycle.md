# Development lifecycle

> Build and check the skeleton before asking a model to fill the business rule.

Use this workflow for the [planned Rust pilot](../scope.md#rust-mvp). Run one slot at a time until we can measure the cost and quality of an accepted change.

## At a glance

```mermaid
flowchart TB
    Req["Requirements and architecture"] --> Skeleton["Compilable skeleton and open slots"]
    Skeleton --> Baseline["Baseline validation and commit"]
    Baseline --> Review["Architect review"]
    Review --> Slots["Ready independent slots"]
    Slots --> Impl["Small-model implementation"]
    Impl --> Verified["Incremental validation and verified commits"]
    Verified -.->|Next slots| Slots
```

## Stages

1. Agree on the outcome, failure cases, constraints and budgets with the owner. Have an independent author write the project acceptance cases.
2. Select the smallest compatible shape or describe the graph directly. Bind names, types and units. Mark missing structure, business logic or evidence as explicit slots.
3. Build and test the skeleton. Commit the baseline with its pins and evidence. Ask the architect to check ownership and interfaces.
4. Send the next ready slot and its contract to the implementer. Validate the change in isolation. Commit only what the evidence supports.

## How to brief the architect

For the Rust pilot, have the architect write one [blueprint](architecture-model.md#blueprint-vocabulary) and assign the named policies and acceptance cases to the implementer.

Give the architect the business request, project vocabulary, acceptance cases and one worked binding. Supply compatible shapes, contracts, idioms, constraints and required checks through the harness API. Before selecting components, sketch the flow in [business pseudocode](../../README.md#what-to-tell-your-coding-agent). Then map each reusable operation to a pattern, its inputs and its required outputs. Group operations that share state and check whether one component covers them. Leave simple standard library calls inline.

> Use the scaffold for the mechanics. Name public modules, types, operations, errors and tests in the words someone doing the work would use. Show me who owns the state, what can fail and which decision needs custom code. If two meanings fit, show a case where the answers differ and ask before binding.

For example, 13 jobs at six per page give two full pages or three pages to display every job. Bind `floor_div(dividend, divisor)` to `full_pages_for_items(item_count, page_size)` only for full pages. Reject zero at the caller. A request to display every job needs a different contract.

### Train tool selection

The [training experiment](https://github.com/SharurTrading/flatcode-rs/issues/9) asks for one command per turn. An architect supplies the plan. A worker can list assignments, inspect one rule, look up existing types and calls, preview or generate a project, export a requested feature and run local checks. Application acceptance stays with the reviewer.

From the checkout, choose a new output directory and run the [generator](../../tools/tool_training.py) with Python 3.12 or newer.

```sh
cargo build --locked --bin flatcode
python3 tools/tool_training.py target/tool-data
```

The generator runs commands in disposable projects. [Practice questions](../../tools/tool_practice.py) and [scenarios](../../tools/tool_scenarios.py) reuse successful commands from the same project. The worker learns to choose a tool, resolve similar names, recover after a rename and distinguish a preview from an approved write. Examples exclude snippet source, catalog identifiers, chat logs and grader code.

| File | Rows | Use |
| --- | ---: | --- |
| `train.jsonl` | 8,715 | Train from the base model. This includes all 900 original examples. |
| `valid.jsonl` | 204 | Monitor validation loss on separate businesses and phrasing. |
| `test.jsonl` | 204 | Repeat the original comparison after training. |
| `challenge.jsonl` | 102 | Check generalisation on four new businesses and unseen requests. |

Each row contains a user request and one assistant command in `messages`. Use the model's chat template. Keep both test files out of training and validation. Score command arguments and side effects separately from training loss. Test application quality independently.

Pass the worker's reply to the [guard](../../tools/tool_guard.py) on standard input from a trusted workspace. For example, run `python3 tools/tool_guard.py < reply.txt` from this checkout. The guard runs supported inspections and previews without a shell. It refuses project writes, file exports and Cargo checks by default. To authorise one such operation, the trusted caller supplies the exact argument tuple to `run_proposal` as `approved`. Never derive approval from the model reply. Keep the worker away from direct shell and filesystem access. The guard only covers calls routed through it.

### Preview before generating

For the [job runner](architecture-model.md#the-job-runner), the architect should be able to hand back a preview this short.

| Question | Example answer |
| --- | --- |
| Who owns a job? | `JobStore` alone changes its state. |
| Which decision belongs to the business? | `JobScheduler` decides whether a job is due using `scheduled_at` and the supplied time. |
| What stays in the scaffold? | Bounded delivery of `RunJob`, worker supervision, cancellation and shutdown. |
| What would expose the wrong rule? | `job_does_not_start_before_scheduled_time` observes the actual worker. Also check the exact boundary. |
| What does the implementer receive? | The eligibility slot, its inputs and units, allowed dependencies, examples and protected acceptance criteria. |

Keep generic helpers generic and registry IDs in provenance. Preview the interface, docs and tests together. Reject collisions, misleading units and wording that promises a different result. Use a semantic rename for an existing symbol and recheck dependents. A new reader should be able to find the rule and its failure test without consulting a template.

## The skeleton is a milestone

The skeleton compiles. Test the real interfaces, state ownership, backpressure, supervision, delivery, failure and shutdown. Run any required measurements on working paths. Record open architecture, implementation and verification slots. Keep missing behavior disabled and visible.

The architect reviews the skeleton before handing out implementation work.

## Baseline commit

The baseline commit records source and ID markers, the intended architecture, immutable snippet instances and lockfile, transaction claims, open slots, evidence receipts and performance baselines established so far. The architecture, provenance and evidence records are committed with the source, so a clone can rebuild the query index without the original machine or database; inherited knowledge, conformance and evidence reuse also require the pinned snippet packages, required artifacts and the recorded materialization. Later work happens as transactions against that baseline. A different model, or a human, can resume from the commit and the graph without relying on a previous conversation. The storage model is in [provenance and storage](provenance.md).

The baseline is a starting point, not a claim that the application is complete. Its open slots and disabled capabilities are part of its state.

## Slots and scheduling

An architecture slot is filled by a child architecture. An implementation slot is filled by business logic. A verification slot is filled by missing proof or test evidence. The task graph is derived from their dependencies and contracts, not planned free-form by a model.

A ready slot has all prerequisites satisfied. Independent ready slots can be assigned in parallel, each with its own isolated transaction; see [Semantic editing](semantic-editing.md). A slot that cannot be resolved becomes a missing capability or an escalation, not an invented implementation.

### One stage, three roles

The architect or human gives the stage a goal, caller types, constraints and independent acceptance cases. Keep the business brief separate from the short request for a reusable operation. For registry triage, ask for groups of mutually dependent packages. The application decides which groups block a release.

1. **Flatcode agent.** A low-cost model chooses the folder layout and a component for each requested operation. It can return a choice and a new file path, or ask one question when the difference matters. Only the harness writes the selected files and runs their checks. The agent cannot supply code, overwrite files, edit contracts or approve work.
2. **Business agent.** Give it the brief, files, callable interfaces, assumptions and remaining decisions. It wires the modules into the application, uses domain names and tests its rules. For example, import `strong_components` as `dependency_groups`. Keep validated files intact for reuse. A changed implementation needs fresh checks.
3. **Architect or human.** Run CI against the combined project, including independent acceptance. Return a wrong component or layout to the Flatcode agent and a failed business rule to the business agent. Include the failing case and expected behavior. Accept only after required checks and review pass.

The client coordinates the roles. A message can carry the request and reply without exposing tool commands to either agent. The [registry trial](../proof-of-concept.md) used fresh agents for both roles. The [coordinator](../../src/interfaces/stage.rs) holds the session open, submits one layout reply and keeps the original inventory outside the editable project for CI.

For parallel features, fix shared types and state ownership once. Start each agent from the same revision with its own files. For a shared library, send the relevant `flatcode-dev handoff DIRECTORY MODULE…` output. Return interface conflicts to the architect. In Rust, check a shared function with a caller-owned signature such as `const _: SelectPage = dispatch::select_page;` and run `cargo test` and `cargo clippy --all-targets -- -D warnings` across feature boundaries.

## Completeness gates

The engine distinguishes a skeleton from a finished feature and a finished feature from a release.

- Unimplemented behavior is registered as a slot. It is never represented by a silently wrong default, a dummy value or `todo!` in a production path.
- A completion claim for a component requires the obligations that component declares, including required performance budgets. The shared [validation rules](../../AGENTS.md) apply.
- A release requires no open release-blocking slots, no fresh-evidence gaps for required properties or performance budgets and no disabled capabilities that the release claims to provide.
- Required public documentation is present, its examples pass as required tests and rustdoc builds without the warnings or broken links the repository requires.
- Disabled capabilities are visible to the user and cannot be switched on without the corresponding validated implementation.

These gates are claims about evidence, not about how much code exists.

## After the baseline

Implementation proceeds slot by slot. Each increment runs its required validation and benchmark measurements, commits source, records, lockfile, claims and fresh receipts together, and rebuilds the local index afterward. If a change invalidates a proof, contract, architecture rule or measurement input, only the affected obligations are rechecked; unrelated evidence is retained. Merged trees are validated as new inputs. See [Verification](verification.md), [Performance](performance.md) and [Provenance and storage](provenance.md#transactions-git-and-merges).

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Skeleton | The architect can define any subgraph directly. A selected shape supplies its protected graph, lifecycle and checks. Both paths need the same baseline evidence. |
| Q2 · Open slot | Expose ID, owner, purpose, required ports, constraints, dependencies, blocked claims and reason in both the graph and harness. Keep the missing behavior disabled. |
| Q3 · Gates | Development can preview incomplete work. Verify each claimed increment and recheck the combined tree on merge. Release requires every promised capability and its current evidence. |
| Q4 · Test ownership | The shape tests its reusable interactions. An independent project author specifies acceptance for real bindings, business rules and end-to-end failures. |
| Q5 · Measurements | Measure real startup, routing or shutdown paths when required. A stub cannot establish business throughput. Keep that budget pending until the full path runs. |

## Related documents

- [Snippets](snippets.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Documentation and comments](documentation.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)

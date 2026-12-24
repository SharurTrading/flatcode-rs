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

The [tool experiment](https://github.com/SharurTrading/flatcode-rs/issues/9) trains a small model to propose one command per turn. Learn the interface from examples and retrieve implementations from the current catalog. The [rental experiment](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#rental-build-and-maintenance) keeps navigation training separate from the coder.

V4 teaches the same commands an agent uses in a generated project. From a trusted checkout, use Python 3.12 or newer and two fresh output directories. The [first generator](../../tools/tool_training.py) exercises the CLI in disposable projects. The [second](../../tools/worker_v4_data.py) adds [maintenance tasks](architecture-model.md#navigate-a-generated-project) and multi-turn recovery cases.

```sh
cargo build --locked --bin flatcode
python3 tools/tool_training.py target/tool-data
python3 tools/worker_v4_data.py target/tool-data target/worker-v4
```

Use **only** `target/worker-v4/train.jsonl` (22,715 conversations) for training and `valid.jsonl` (528 conversations) for evaluation during training. Use the model’s chat template for the `messages` rows. V4 already includes the original examples. The model learns commands and arguments, including how to recover from missing or ambiguous names. It receives no snippet implementations as training targets.

Keep `evaluation/` out of training and validation. The manifest reports counts by operation and project family. Navigation examples use distinct businesses across splits but share two workflow shapes and templated phrasing. Measure generalization separately on unseen applications and unprompted descriptions.

For a blind comparison, [export prompts](../../tools/worker_score.py) without the final answer. Collect one JSON object per line with the supplied integer `id` and the model’s raw `reply`. Score both the stock and tuned models on the same prompts. Repeat for `challenge` and `recovery`.

```sh
python3 tools/worker_score.py target/worker-v4/evaluation/test.jsonl > prompts.jsonl
python3 tools/worker_score.py target/worker-v4/evaluation/test.jsonl --replies replies.jsonl
```

The scorer compares parsed arguments without executing proposals. Missing responses remain in the total. Matching the first two words alone can miss a wrong selector or a missing preview flag. Inspect rejections and unexpected requests for approval separately.

For live use, run [the guard](../../tools/tool_guard.py) from the generated root with one proposal on stdin. Writes and Cargo require the trusted caller to supply the independently approved argument list to `run_proposal`. The guard covers only routed calls. Keep the worker away from direct shell and filesystem access.

The earlier [Gemma comparison](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#earlier-measurements) used 9,155 conversations and the [V3 vocabulary](../../tools/worker_trial.py). Its score applies only to that experiment.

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

For an existing app, start with a [project lookup](architecture-model.md#navigate-a-generated-project). The architect owns intent and complex decisions. A tool specialist can retrieve the rule and likely callers. Give the coding agent the file, observed signature, contract and relevant test locations. Check the source for unresolved references and route ambiguity back to the architect.

1. **Architect.** Sketch the business flow, give state a single owner and describe the features in the blueprint. Keep an independent copy of the plan and executable acceptance cases. Flatcode resolves the dependencies.
2. **Implementer.** Read the full plan. Use `flatcode task` for assignments and `flatcode show` for generated interfaces. A tool specialist can supply those lookups. Give the coding model the owned file, imports, signature and a failure case. Implement the business rule and test it in the generated project.
3. **Reviewer.** Check the combined application against the approved plan. Send the failing case and diagnostic back to the implementer. Return architecture mismatches to the architect. Accept only after required checks and review pass.

We [tested splitting navigation and implementation](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#warehouse-change) between two local models. The earlier [stage coordinator](../../src/interfaces/stage.rs) supports a separate experiment with file layout and delivery.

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

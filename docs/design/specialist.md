# Specialist

> A small model can learn the tools while the catalog grows independently.

In the [local model comparison](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#rental-build-and-maintenance), Muse wrote the Rust and tests. A smaller model suggested read-only lookups. The architect can also use the same tools directly. Generation works without either model.

The broader research role below is a design goal. It requires evidence that the specialist can distinguish similar contracts and ask for clarification when a choice would change behavior.

## At a glance

```mermaid
flowchart TB
    Request["Natural-language request"] --> Research["Specialist research"]
    Direct["Direct typed API"] --> Engine["Engine and records"]
    Research -->|Queries| Engine
    Engine -->|Evidence and records| Research
    Research --> Brief["Structured brief"]
    Brief --> Architect["Architect decision"]
    Architect -->|Approval| Transaction["Transaction"]
    Transaction --> Engine
```

## Role and access

The specialist can inspect records, follow dependencies and summarize trade-offs for the architect. Applying a proposal is a separate transaction.

| Interface | Purpose | Authority |
| --- | --- | --- |
| Direct typed API | Precise deterministic operations | Primary, always available |
| Natural-language specialist | Multi-step investigation and recommendations | Advisory proposals over the same typed API |

The specialist has no privileged ability to bypass contracts, validation or permissions. Both interfaces end in the same deterministic operations and transactions.

The [navigation helper](../../tools/project_choice.py) accepts a request and a callback that returns one `Lookup` value. A known pin or compiler error location can skip the model. Flatcode takes arguments from the original request. A caller gets a read-only argument list, a request for clarification or an unsupported result. The helper runs nothing. Keep model confidence thresholds in the callback.

## What it investigates

The specialist is useful when the request is ambiguous or requires comparing candidates rather than issuing one exact lookup. Its operating modes can be narrow and have separate tool permissions, context and output shapes.

| Mode | Purpose |
| --- | --- |
| `discover` | Find snippets and capabilities that match an intent |
| `investigate` | Explore the current architecture and its dependencies |
| `compare` | Compare candidates, guarantees, costs and performance evidence |
| `benchmark` | Request or compare measurements against a declared profile |
| `compose` | Propose compatible component combinations |
| `audit` | Find architectural or verification gaps |
| `diagnose` | Investigate a failed validation and its likely causes |
| `impact` | Determine what a proposed change could affect |
| `resolve` | Resolve parameters, slots and remaining decisions |

Research modes do not commit source or architecture changes. They may request benchmark measurements, which produce scoped evidence without modifying the implementation. Proposals are returned to the architect; applying them requires a separate explicit operation.

## Performance-aware research

When a request concerns speed, the specialist does not estimate performance from complexity labels. It filters candidates for correctness and architectural compatibility, checks evidence produced on a compatible environment and workload, and requests measurements for eligible unmeasured candidates when policy allows. It returns measured evidence with its profile and environment, alongside memory use, construction cost, contracts and verification coverage. [Performance](performance.md#discovery-and-selection) shows an illustrative candidate table.

The specialist must not present a result from unrelated hardware as evidence for the target environment, or compare a measurement against another candidate's theoretical complexity as if both were measured. It may report that no compatible evidence exists and name the benchmark profile required to produce it.

## Structured brief

> “I need an egui app that imports files in the background, shows progress and lets me cancel. Which architecture should I use?”

First establish whether the jobs must survive an app restart. For short-lived work in one process, an illustrative answer would look like this.

| Decision | Recommendation |
| --- | --- |
| Shape | An egui shell with supervised background jobs. Keep file I/O off the UI thread. |
| Required parts | Bounded job submission, a worker supervisor, job state owner, progress snapshots, cancellation and shutdown. |
| Optional parts | A worker pool for concurrent imports. Add it only when needed. |
| Business slot | How to parse each record and report a rejected import. |
| Alternative | If work must survive restarts, look for durable job storage and recovery. Flag the gap if the catalog lacks either. |

A real answer must resolve the shape and every proposed package to a version and evidence reference. Show wiring, assumptions, incompatible choices and unanswered questions. Mark missing capabilities explicitly. Let the caller expand any part for detail. The architect or an authorized human decides whether to use it.

## Experiment with a decision model

For the [small-agent handoff](https://github.com/SharurTrading/flatcode-rs/issues/9), compare direct [project lookups](architecture-model.md#navigate-a-generated-project) with a small classifier and a tool-trained model. Given a request and the available project names, choose one read operation and a selector, ask for clarification or escalate to the architect. Known names can go straight to the engine.

Use unseen projects with renamed rules, ambiguous names, broken builds and changed callers. Compare with an architect using `grep` and file reads. Score correct files, relevant tests and missed callers first, then unnecessary calls, context size and cost. Keep a router only if it helps on held-out changes. The trusted harness validates each proposal. The router cannot approve writes, execute code or certify a result.

## Fine-tuning and routing

We trained small models to choose Flatcode commands, then stopped, because Muse and the architect can call them directly. The [scripts](https://github.com/SharurTrading/flatcode-rs/tree/4e2ff01df069114de14ae2252428f74838a994ef/tools) stay in Git history.

Use exact calls for known items. Try a generic model on ambiguous requests first. If the [search comparison](evaluation.md#testing-catalog-search) exposes a recurring problem after the API stabilizes, try fine-tuning. Choose the smallest local model and quantization that meet the agreed quality and latency targets on the intended hardware.

Use permitted, redacted examples of requests, clarifying questions, typed queries, tool responses, rejected candidates and independently reviewed selections. Include cases where nothing fits. Record provenance and permissions under Q3 below. Keep evaluation tasks separate. The model suggests a plan. The engine rechecks IDs, compatibility and evidence against current inputs.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Model size | Assume no minimum size. Qualify each exact model and quantization on repeated held-out tasks for intent, evidence references and escalation within budget. |
| Q2 · Deployment | Start with the typed API. Offer the specialist as an optional local client with advisory access. Applying a proposal requires separate authorization. |
| Q3 · Trajectories | Exclude training from M1. Only retain training candidates with source, revision, model, permitted uses, consent where needed, redaction and separation from evaluation data. |
| Q4 · Intent | Score business bindings, constraints, alternatives and clarification against an independent rubric. Report schema validity and reference resolution separately. |
| Q5 · Measurement | Request a permitted run only for a compatible candidate when missing, stale or incomparable data affects a decision. Otherwise reuse matching evidence or report the gap. |

## Related documents

- [Snippets](snippets.md)
- [Architecture model](architecture-model.md)
- [Performance](performance.md)
- [Evaluation](evaluation.md)

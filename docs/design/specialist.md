# Specialist

> An optional research agent that turns intent into engine queries and returns verifiable engineering briefs.

Use direct typed calls for the [Rust MVP](../scope.md#rust-mvp). Consider this optional client only if the trial shows that finding and comparing parts costs substantial time or leads to wrong choices. Test a generic model first.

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

Keep the brief short. Return the request ID, pinned registry revision, compatible candidates, rejected alternatives and the reason for each decision. Link guarantees and measurements to real evidence. Identify unverified assumptions, open slots and the next question for the architect.

For example, an unbounded sender cannot satisfy the scheduler's bounded port. Show the incompatible limit and point to the port contract. If no compatible package exists, report the missing capability. The engine validates references against the current records. Regenerate the brief when those inputs change.

## Fine-tuning and routing

Use direct calls for exact operations. Route ambiguous comparisons to a specialist only if it improves decisions or saves time on held-out tasks. Ask a human about product choices. Escalate unsupported engineering problems to a stronger model or a human.

Training is outside the pilot. Consider it only after the API stabilizes and a measured problem remains. Use permitted examples of query planning, rejected candidates, diagnostic steps and escalation. Retrieve current registry facts at runtime. Evaluate intent and evidence quality separately from output format.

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

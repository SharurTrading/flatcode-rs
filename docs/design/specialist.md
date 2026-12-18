# Specialist

> An optional research agent that turns intent into engine queries and returns verifiable engineering briefs.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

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

## A research agent, not a wrapper

The specialist is a semantic front end to the engineering environment. It can run many cheap engine queries, inspect contracts and candidates, follow dependencies and return a compressed, evidence-linked brief. The architect spends its reasoning on decisions rather than information gathering.

It is a product capability, not merely an inference-provider implementation detail. The engine remains fully usable without it.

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

A natural-language request should produce a structured result rather than a chat answer. One illustrative shape:

```yaml
research_result:
  request_id: research_0042
  registry_revision: abc123

  candidates: []
  compatible_components: []
  incompatible_components: []

  established_guarantees: []
  unverified_assumptions: []

  performance_results: []
  required_benchmark_profiles: []

  architectural_decisions: []
  clarification_required: []

  missing_capabilities: []
  implementation_slots: []

  recommended_next_queries: []
  evidence_references: []
```

Every claim about compatibility, verification or performance references an actual engine record. The engine validates returned IDs, versions and evidence references; the specialist must not invent guarantees or recommend snippets that do not exist. The most useful brief is not the longest one: it states the candidates, the decisions the architect must make, the unresolved assumptions and the next queries worth running.

## Context compression

The specialist's main value is not only answering a question. It can inspect dozens of manifests, contracts and compatibility results and return a short brief with references, so the architect does not carry the raw research context. The brief is a derived view of engine state; it is not a new source of truth and can be regenerated after registry or architecture changes.

## Fine-tuning and routing

Start with a generic model. The following training options are outside M1 and would require a separate decision after the typed API and schemas stabilize.

- Train on engine operations, schemas, query planning, benchmark-profile selection, error interpretation and escalation, not on memorized registry contents. Retrieval supplies the current registry; fine-tuning teaches how to operate the engine.
- Generate training examples from the engine: valid operations, natural-language requests, executed operations, negative examples, failed compatibility checks and multi-step research trajectories.
- Evaluate against held-out tasks and registry revisions, including out-of-distribution requests. Structural validity is not the same as correctly understanding the user's intent; measure both.
- Route exact operations directly to the engine. Use the specialist for ambiguity, multi-step investigation and comparison. Escalate unresolved novel problems to a stronger model or a human.

| Request | Preferred path |
| --- | --- |
| Exact snippet ID or known component | Direct engine call |
| Simple deterministic search | Engine search |
| Ambiguous natural-language request | Specialist |
| Complex architecture comparison | Specialist, then architect |
| Novel algorithm or unsupported pattern | Primary or frontier model |
| Product decision or changed requirement | Human |

The specialist can be run in several independent sessions for parallel research. Those sessions do not need different model weights; they need different objectives, modes and permissions.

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

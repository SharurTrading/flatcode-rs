# Documentation

> Start with the next working change. Follow the links for detail when you need it.

The [README](../README.md) shows what works today. The [scope](scope.md) separates the reviewed design from the first implementation.

## At a glance

| I want to | Start with |
| --- | --- |
| Generate a Rust project | [Quick start](../README.md#quick-start) and [blueprint vocabulary](design/architecture-model.md#blueprint-vocabulary) |
| Maintain a generated app | [Trace a rule to files, callers and tests](design/architecture-model.md#navigate-a-generated-project) |
| See the results | [How local models added a feature and repaired two bugs](proof-of-concept.md) |
| Train a tool specialist | [Generate V4 tool examples and score held-out replies](design/development-lifecycle.md#train-tool-selection) |
| Understand the roadmap | [Rust MVP](scope.md#rust-mvp) and [design choices](design/README.md) |
| Teach an architect to use a scaffold | [Business names and slot handoff](design/development-lifecycle.md#how-to-brief-the-architect) |
| Plan a Rust snippet batch | [Choose gaps, review candidates and test delivery](../catalog/rust/README.md#plan-the-next-batch) |
| Decide how much testing to do | [Snippet and architecture checks](design/snippets.md#how-much-validation-is-enough) and [benchmark policy](design/performance.md#performance-requirements-and-policies) |
| Compare local models | [Paired trial and decision criteria](design/evaluation.md#first-measurable-slice) |
| Change Flatcode | [Repository law](../AGENTS.md), [local workflow](workflow.md#direct-pushes-through-mvp) and [review checklist](../.github/REVIEW_CHECKLIST.md) |
| Write Rust or documentation | [Rust idioms](rust-idioms-and-patterns-review.md) and [Markdown style](markdown-style-guide.md) |

## Sub-indices

| Index | Maps |
| --- | --- |
| [Design documents](design/README.md) | Intended mechanisms and the full list of design documents |
| [Trial results](../results/README.md) | Raw measurements behind the [evaluation](design/evaluation.md) trials |
| [Domain](../src/domain/README.md) | The pure, language-neutral core and its subareas |
| [Application](../src/application/README.md) | Use cases, outbound port definitions and their subareas |
| [Adapters](../src/adapters/README.md) | Outbound implementations of application ports, grouped by target language |
| [Interfaces](../src/interfaces/README.md) | Inbound entry points, currently the command-line interface |
| [Rust catalog](../catalog/rust/README.md) | Working components, tests and authoring guidance |
| [Registry publication](design/snippets.md#registry-publication) | Package layout and batch manifest for reviewed releases |

## Related documents

- [AGENTS.md](../AGENTS.md) — repository law
- [Repository README](../README.md) — product overview and current status
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md) — what a frontier reviewer at Astra 6.3 or better checks before approval is recorded

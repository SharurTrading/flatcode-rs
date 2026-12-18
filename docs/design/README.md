# Design documents

> The intended design of Flatcode's core mechanisms, beyond the overview in the main README.

These documents describe capabilities that are meant to shape the engine. None of them is implemented yet. [AGENTS.md](../../AGENTS.md) remains repository law, and the [README](../../README.md) is the overview; where a design document and a law disagree, the law wins.

## At a glance

```mermaid
flowchart TB
    subgraph Foundation["Foundation and reusable knowledge"]
        Arch["Architecture model"]
        Prov["Provenance and storage"]
        Snip["Snippets"]
        Perf["Performance"]
        Doc["Documentation and comments"]
    end
    subgraph Change["Change and assurance"]
        Edit["Semantic editing"]
        Life["Development lifecycle"]
        Ver["Verification"]
    end
    Spec["Specialist"] -.-> Foundation
    Spec -.-> Change
    Foundation --> Change
    Change --> Eval["Evaluation"]
```

## Documents

| Document | Covers |
| --- | --- |
| [Architecture model](architecture-model.md) | Intended and observed architecture, entity identity, ownership, enforcement, reconciliation and human views |
| [Provenance and storage](provenance.md) | Durable project records, source identity, snippet pinning, evidence storage and the rebuildable query index |
| [Snippets](snippets.md) | Recursive composition, typed slots, granularity, discovery, versions and upgrades |
| [Performance](performance.md) | Performance characteristics, benchmarks, policies, adapters, registry benchmark reuse and selection |
| [Documentation and comments](documentation.md) | API documentation, required sections, comments, rendering and preservation |
| [Semantic editing](semantic-editing.md) | Semantic operations, transactions and parallel isolation |
| [Development lifecycle](development-lifecycle.md) | Skeleton-first development, baseline commits, completeness gates and parallel slots |
| [Verification](verification.md) | Incremental evidence, dependencies, caching, result states and registry CI/CD reuse |
| [Specialist](specialist.md) | Research agent, discovery interface, structured briefs and training plan |
| [Evaluation](evaluation.md) | Metrics and experiments that test the thesis |

The M1 decision tables follow the [original question order](https://github.com/SharurTrading/flatcode-rs/tree/5999e6a46ba230c4ebc24daeb7b7a7a5e73b0594/docs/design) in each document. For example, `snippets.Q2` means row Q2 in [Snippets](snippets.md#m1-decisions). The [baseline review](https://github.com/SharurTrading/flatcode-rs/issues/1) records the verdict and the reviewed revision.

## How to read them

The main README states what Flatcode is for and how the workflow changes. A design document owns one mechanism in detail and links to the document that owns another concept rather than repeating it. The [Markdown style guide](../markdown-style-guide.md) applies to all of them.

A design document is a contract for implementation, not evidence that the implementation exists. When code and a design document disagree, the repository laws and the implemented tests are the current state; open an update to the document in the same change that fixes the code.

## Related repository documents

- [Documentation hub](../README.md) — map of the repository's documents by reader goal
- [Scope and M1](../scope.md) — product scope, M1 definition of done and scope control
- [Repository workflow](../workflow.md) — issues, labels, pull requests, CI gates, snippet batches and frontier review
- [Frontier review checklist](../../.github/REVIEW_CHECKLIST.md) — what a frontier reviewer at Astra 6.3 or better checks before approval
- [Repository README](../../README.md) — overview and product goals

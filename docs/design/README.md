# Design documents

> The intended design of Flatcode's core mechanisms, beyond the overview in the main README.

These documents describe capabilities that are meant to shape the engine. None of them is implemented yet. [AGENTS.md](../../AGENTS.md) remains repository law, and the [README](../../README.md) is the overview; where a design document and a law disagree, the law wins.

| Document | Covers |
| --- | --- |
| [Architecture model](architecture-model.md) | Intended and observed architecture, entity identity, ownership, enforcement, reconciliation and human views |
| [Snippets](snippets.md) | Recursive composition, typed slots, granularity, discovery, versions and upgrades |
| [Performance](performance.md) | Performance characteristics, benchmarks, policies, adapters and selection |
| [Semantic editing](semantic-editing.md) | Semantic operations, transactions and parallel isolation |
| [Development lifecycle](development-lifecycle.md) | Skeleton-first development, baseline commits, completeness gates and parallel slots |
| [Verification](verification.md) | Incremental evidence, dependencies, caching and result states |
| [Specialist](specialist.md) | Research agent, discovery interface, structured briefs and training plan |
| [Evaluation](evaluation.md) | Metrics and experiments that test the thesis |

## How to read them

The main README states what Flatcode is for and how the workflow changes. A design document owns one mechanism in detail and links to the document that owns another concept rather than repeating it. The [Markdown style guide](../markdown-style-guide.md) applies to all of them.

A design document is a contract for implementation, not evidence that the implementation exists. When code and a design document disagree, the repository laws and the implemented tests are the current state; open an update to the document in the same change that fixes the code.

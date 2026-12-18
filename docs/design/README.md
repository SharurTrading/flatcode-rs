# Design documents

> The working design and the smallest part of each mechanism needed for the Rust pilot.

Start with the [first working change](../scope.md#first-working-change). Use the pilot results to guide [egui and backend coverage](../scope.md#beyond-the-pilot). These are decisions for implementation. The [local demo](../../README.md#development) builds and checks a bound function or a job application using embedded fixtures. Read the page for the mechanism you are changing.

## At a glance

| Design | Use in the pilot | Revisit when |
| --- | --- | --- |
| [Architecture](architecture-model.md) | Give job state one owner and connect explicit typed ports. | A rule change crosses unrelated components. |
| [Snippets](snippets.md) | Start with a known ID, exact pin, declarative bindings and protected checks. | A second use exposes a different contract. |
| [Development lifecycle](development-lifecycle.md) | Verify one skeleton, then fill one business slot at a time. | Work repeatedly needs context outside its slot. |
| [Semantic editing](semantic-editing.md) | Preview one change, validate it in isolation and commit or discard it. | Independent edits need coordination. |
| [Provenance](provenance.md) | Commit identity, bindings, pins and receipts. Rebuild from Git and pinned inputs. | Rebuilding slows the trial or loses information. |
| [Verification](verification.md) | Report the exact guarantee, stage and reason a check passed or blocked. | A defect escapes or a change invalidates too much work. |
| [Documentation](documentation.md) | Render names, units and examples from the same bindings as the code. | A reader misunderstands a rule or its failure mode. |
| [Performance](performance.md) | Test capacity and ordering. Measure speed only for a named decision. | A real workload or budget requires a comparison. |
| [Evaluation](evaluation.md) | Compare identical tasks with and without the scaffold. | Review the results before adding more patterns. |
| [Specialist](specialist.md) | Use direct typed calls. Leave the optional research agent out. | Finding a compatible part becomes a measured bottleneck. |

## Revising a decision

Use the current choice until a failing case, measurement or changed requirement gives a reason to revise it. Put the example and the decision on the issue, update the owning page and its checks together, and revalidate affected claims. [Scope changes](../scope.md#scope-control) belong to the maintainer. [Repository law](../../AGENTS.md) governs work on Flatcode.

The M1 decision tables follow the [original question order](https://github.com/SharurTrading/flatcode-rs/tree/5999e6a46ba230c4ebc24daeb7b7a7a5e73b0594/docs/design) in each document. For example, `snippets.Q2` means row Q2 in [Snippets](snippets.md#m1-decisions). The [baseline review](https://github.com/SharurTrading/flatcode-rs/issues/1) records the verdict and the reviewed revision.

## Related repository documents

- [Documentation hub](../README.md) — map of the repository's documents by reader goal
- [Scope and M1](../scope.md) — product scope, M1 definition of done and scope control
- [Repository workflow](../workflow.md) — issues, labels, pull requests, CI gates, snippet batches and frontier review
- [Frontier review checklist](../../.github/REVIEW_CHECKLIST.md) — what a frontier reviewer at Astra 6.3 or better checks before approval
- [Repository README](../../README.md) — overview and product goals

# Design documents

> Start with a blueprint, generate Rust and hand off the business rules.

The [quick start](../../README.md#quick-start) and [blueprint vocabulary](architecture-model.md#blueprint-vocabulary) cover the working interface. The [experiments](../proof-of-concept.md) measure tool selection and application quality. The designs below also describe longer-term goals, including [egui and backend coverage](../scope.md#beyond-the-pilot).

## At a glance

| Design | Use in the pilot | Revisit when |
| --- | --- | --- |
| [Architecture](architecture-model.md) | Give job state one owner and connect explicit typed ports. | A rule change crosses unrelated components. |
| [Snippets](snippets.md) | Start with a known ID, exact pin, declarative bindings and protected checks. | A second use exposes a different contract. |
| [Evaluation](evaluation.md) | Compare identical tasks with and without the scaffold. | Review the results before adding more patterns. |

## Revising a decision

Use the current choice until a failing case, measurement or changed requirement gives a reason to revise it. Put the example and the decision on the issue, update the owning page and its checks together, and revalidate affected claims. [Scope changes](../scope.md#scope-control) belong to the maintainer. [Repository law](../../AGENTS.md) governs work on Flatcode.

The M1 decision tables follow the [original question order](https://github.com/SharurTrading/flatcode-rs/tree/5999e6a46ba230c4ebc24daeb7b7a7a5e73b0594/docs/design) in each document. For example, `snippets.Q2` means row Q2 in [Snippets](snippets.md#m1-decisions). The [baseline review](https://github.com/SharurTrading/flatcode-rs/issues/1) records the verdict and the reviewed revision.

## Related repository documents

- [Documentation hub](../README.md) — map of the repository's documents by reader goal
- [Scope and M1](../scope.md) — product scope, M1 definition of done and scope control
- [Repository workflow](../workflow.md) — issues, labels, pull requests, CI gates, snippet batches and frontier review
- [Frontier review checklist](../../.github/REVIEW_CHECKLIST.md) — what a frontier reviewer at Astra 6.3 or better checks before approval
- [Repository README](../../README.md) — overview and product goals

# Can a local model build on code we’ve already checked?

**Flatcode lets an architect describe the system once and reuse Rust code with its tests.** The local model can concentrate on business decisions, such as which deliveries qualify for a discount. New components can enter the catalog without retraining the model.

```mermaid
flowchart LR
    A[Architect writes a blueprint] --> B[Flatcode connects tested components]
    B --> C[Local model adds business rules]
    C --> D[Independent checks on the app]
    D --> E[Change a rule and retest]
```

## What can we check once and reuse?

A billing helper can prove it will never wrap a huge bill into a small one. It cannot decide which price the customer agreed to. We check those questions separately.

| Question | Evidence so far |
| --- | --- |
| Does the reusable code follow its stated rules? | [Verus verified 16 functions](design/evaluation.md#blueprint-rate-checks) against their specifications. Each proof rejected a deliberately broken version. |
| Do components work together? | [44 property tests](design/evaluation.md#catalog-property-checks) exercise 81 modules including dependencies. Kani also verified 12 of those properties within their stated input ranges. |
| Can a blueprint supply expected answers? | The [same pricing rule format](../examples/blueprints/credits.toml) handled water credits and freight bills. The reference calculation and both Rust apps matched [1,362 independent cases](design/evaluation.md#blueprint-rate-checks). |

One lesson came from a delivery window. Random timestamps missed a change that rejected deliveries exactly at opening time. Kani caught it. After adding exact boundaries for time and rounding, the tests caught **9 of 9** planted bugs, up from **7 of 9**. This was a repeat on known faults. The pricing and verification trials measured the tools directly.

## Did it help the coder?

In an earlier [supervised depot trial](design/evaluation.md#cold-chain-build-and-maintenance), stock Muse Glimmer 1.5 30B ran locally on a 32 GB M2 Max. One run started with an empty Rust library. The other received an architect’s blueprint. Each built its own delivery service, then changed clinic fees and van eligibility in its own code.

| Result | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Independent checks after the changes | 18/18 | 18/18 |
| Planted bugs caught by the app’s own tests | 14/16 | 13/16 |
| Output tokens for maintenance | 7,555 | 5,165 |
| Total output tokens for build and maintenance | 28,689 | 25,193 |

Flatcode used **32% fewer output tokens for maintenance**. The assisted build needed a restart and its tests missed one more bug. The totals exclude blueprint authorship. This trial predates the new shared checks.

**The open question is code quality.** Can a model use those checks to build something easier to maintain? The next comparison should give both paths the same requirements, let each design and maintain its own app, and have reviewers grade both codebases without knowing which used Flatcode.

[Detailed experiments and limitations](design/evaluation.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

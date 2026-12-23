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
| Do components work together? | The [shared checks](design/evaluation.md#catalog-property-checks) exercise 133 modules including dependencies. Kani verified 13 of the 50 properties within their stated input ranges. |
| Can we test a screen before building the app? | [28 automated scenarios](design/evaluation.md#catalog-snapshot) passed across all 26 UI architectures. They exercise actions such as saving a draft, resolving conflicts and resizing a workspace. Visual quality still needs human review. |
| Can a blueprint supply expected answers? | The [same pricing rule format](../examples/blueprints/credits.toml) handled water credits and freight bills. The reference calculation and both Rust apps matched [1,362 independent cases](design/evaluation.md#blueprint-rate-checks). |

**The non-UI architecture tests caught 10 of 10 planted integration bugs.** For example, a booking needs both a van and a driver. We deliberately made the calendar forget the first resource’s busy times when it checked the second. A simple tick-by-tick calculation exposed the double booking. Other tests caught lost invoices and stale search results. These [selected faults](design/evaluation.md#catalog-property-checks) show what the checks can catch. They don’t predict how many unknown bugs remain.

**The architect and coder now see the checks when choosing code.** A [catalog snapshot](design/evaluation.md#catalog-snapshot) flags earlier results as stale when the code or checks change. The finished app still needs its own tests.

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

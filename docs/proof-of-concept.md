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

**The shared tests caught one more bug. The simpler app was easier to maintain.** We gave the same local model, Muse Glimmer 1.5 30B, two empty directories and one [food-bank specification](design/evaluation.md#food-bank-build-and-maintenance). Each run designed and built its own Rust app. Only one had Flatcode. Then we changed who got scarce supplies and how much they paid.

| Result | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Independent checks passed, before and after | 194/194 each | 194/194 each |
| Planted bugs caught by the project’s tests | 10/12 | 11/12 |
| Maintainability, two AI reviewers | 18/20 each | 16/20 each |
| Output tokens including design and repairs | 7,361 | 8,717 |
| Median runtime for 100,000 rows | 41.1 ms | 49.6 ms |

Flatcode caught an outdated stock count and a total that wrapped around. Its tests missed a cancellation that could bring an old request back to life. Both apps needed changes in just two files. The assisted app stored charges twice and leaked memory in test helpers.

**What we’d change next.** Keep the reusable checks, show the model how to test borrowed data safely and let it calculate simple totals directly. This single trial cannot establish a general quality advantage.

[Detailed experiments and limitations](design/evaluation.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

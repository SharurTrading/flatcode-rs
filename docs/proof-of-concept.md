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

**Both reviewers preferred the code from the simpler Flatcode design. It still took more work to generate.** We asked the same local model, Muse Glimmer 1.5 30B, to build a food-bank app twice from scratch, then change who gets scarce stock and how much they pay. Only one run had Flatcode.

The [earlier version](design/evaluation.md#food-bank-build-and-maintenance) routed each lookup through a separate workflow. In the [retest](design/evaluation.md#direct-service-retest), the model called two functions that share one rule for choosing the latest record. It calculated each hub’s total while allocating stock.

| Retest | Muse alone | Muse with direct services |
| --- | ---: | ---: |
| Independent checks passed before and after the change | 194/194 each | 194/194 each |
| Planted bugs caught by project tests | 10/12 | 10/12 |
| Maintainability scores from two AI reviewers | 17 and 17 out of 20 | 18 and 19 out of 20 |
| Output tokens including failed attempts | 7,361 | 10,640 |
| Median runtime on 100,000 lines | 57.2 ms | 64.8 ms |

The reviewers liked the shared revision rule and tests that followed a request from input to printed bill. They still found extra layers. The plain code was identical to the earlier trial, yet its score moved by one point. A small lead on one task is encouraging and uncertain.

**Can we reuse the tests even when the model writes its own code?** Both apps missed a bug that turned a huge bill into a small one. One also missed an older stock count replacing a newer one. The other missed a cancelled request coming back to life.

We wrote [examples](../examples/checks/pantry.toml) of what should go in and what should print. Flatcode generated 20 tests from them. We added the same file to each app without changing its code. [Both suites went from 10 to 12 bugs caught](design/evaluation.md#portable-regression-replay). We knew the misses when we wrote the examples. The next test is to agree on examples before either app is built and see what they catch on a fresh task.

[Detailed experiments and limitations](design/evaluation.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

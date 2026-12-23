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

**On the latest task, Muse alone did just as well and used less output.** We asked the same local model, Muse Glimmer 1.5 30B, to build an EV charging app twice from scratch. Each version had to calculate bills from corrected session records, then add peak pricing and a fee charged only once per account per day.

| [Charging trial](design/evaluation.md#ev-charging-trial) | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Independent cases passed before and after the change | 200/200 each | 200/200 each |
| Correct bill on 100,000 records at both stages | Yes | Yes |
| Planted bugs caught after the change | 12/12 | 12/12 |
| Source files changed for peak pricing | 1 | 2 |
| Output tokens including repairs | 10,994 | 14,137 |

The model wrote fewer lines with Flatcode, but it split peak pricing between billing and reporting. It then rewrote the reporting file twice to fix arithmetic in its own tests. The bills were already right. Both versions needed three repair attempts across the two stages.

## Can we share tests without sharing code?

In a [food-bank replay](design/evaluation.md#portable-regression-replay), adding the same tests to both apps raised detection from 10 to 12 bugs out of 12. We already knew the misses.

For charging, we wrote the [examples](../examples/checks/meter.toml) **before** either build. The 13 generated tests caught five bugs independently. Both projects already caught all five. This trial showed we could reuse checks across designs, with no extra bugs caught.

This trial required whole files. The next experiment should use Flatcode’s existing test editor to correct just the failing test. Keep pricing rules together and measure whether this reduces repairs on a task where the model still makes mistakes.

[Detailed experiments and limitations](design/evaluation.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

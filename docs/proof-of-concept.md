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

**Muse could still handle the warehouse rules on both paths. Flatcode has yet to show it can keep the code easier to change.** We ran the same local Muse Glimmer 1.5 30B model twice. Each run designed its own Rust app with an egui console, saved its own data and maintained its own code.

```mermaid
flowchart LR
    A[Buy stock and reserve orders] --> B[Ship, return and reconcile bills]
    B --> C[Add transfers between sites]
    C --> D[Quarantine one product at one site]
    D --> E[Reopen old data and retest earlier rules]
```

Quarantine has to release the right reservations, stop outbound shipments and still allow returns and incoming stock. We checked the results against a separate implementation and raced workers for the same units.

| [Warehouse trial](design/evaluation.md#warehouse-trial) | Plain Muse | Muse with Flatcode |
| --- | ---: | ---: |
| Initial checks passed | 29/29 | 29/29 |
| After transfers | 38/38 | 38/38 |
| After quarantine | 47/47 | 47/47 |
| Planted faults caught by each final project’s tests | 6/10 | 6/10 |
| Lines in the main business file, including tests | 952 | 885 |

Both apps used a literal `e` before write commands. The original checker expected a number first. The table uses the apps’ shared syntax. Both paths needed help. Plain Muse needed an egui API fix. Assisted Muse initially copied a generated service and needed an explicit instruction to import it.

**What the green checks missed.** Both test suites let reservations exceed stock, accepted excess deliveries and missed orders that kept stock locked after cancellation in deliberately broken copies. Both consoles overflowed a narrow window. Neither app is ready for operators.

**What to try next.** Give the architect responsibility for the boundaries between inventory, orders and settlement. Generate checks for rules spanning those boundaries, then ask Muse to change one subsystem at a time. The question is whether a new policy can stay local while the tests catch mistakes elsewhere.

[Earlier EV charging comparison](design/evaluation.md#ev-charging-trial) · [Food-bank regression replay](design/evaluation.md#portable-regression-replay) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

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

## Can the same model maintain what it built?

**A local model extended a freight app twice.** Flatcode generated the command parser and connected each operation to a Rust function. Muse added refunds and rerouting in two new files. Every existing business file stayed unchanged. Transfers needed two lines in the existing session to track goods in transit.

In the [freight trial](design/evaluation.md#freight-trial), all three releases matched an independent calculator across 135 histories, including restarts. We also deliberately broke seven rules, one at a time.

| Checks on the final app | Planted faults caught |
| --- | ---: |
| Rust tests shipped with the app | 3/7 |
| Automatically checking just below, at and above six limits | 6/7 |
| Both together | **7/7** |

Why check the exact limit? In the [earlier lending trial](design/evaluation.md#lending-desk-trial), a bug refused payment only when a customer had exactly enough money. The new check caught it on replay. In freight, the Rust tests caught a pricing tie that the limit checks missed.

The architect supplied interfaces, a reference calculator and some repairs. This shows how the two kinds of tests complement each other. We haven't measured how unaided Muse would handle this app.

### What happens as the app grows?

The first version copied every customer’s wallet to change one balance. We [reworked the app](design/evaluation.md#freight-transaction-replay) to copy only the records being edited. With 10,000 customers, rejecting an underfunded booking took **0.25 microseconds instead of 19.5**. With 10 customers it took about 0.31 either way. This measures the command handler alone. We made the change in a separate engineering pass and reran the same checks.

### Could a smaller model build the freight engine?

[Ministral 14B](design/evaluation.md#ministral-freight-retest) failed to compile both versions after one repair pass. With separate help, the standalone version passed **0 of 62** histories and the Flatcode version passed **9 of 62**. The repairs differed, so this is a diagnostic result. A separate reference implementation using the same generated architecture passed all 62.

[Adding simple checks](design/evaluation.md#command-guard-replay) for zero quantities, identical endpoints and reused IDs raised the same repaired version from 9 to **11 of 62**. A fresh attempt still failed to build and passed **25 of 62** after help. Moving stock between locations remained the biggest problem.

Flatcode now applies related changes together or discards them together. That protects against half-finished refunds. It still takes a correct business rule to release the right amount of money. Ministral sometimes released one cent per item regardless of price. The generated checks caught that mistake.

## Did it help the coder?

**Giving Muse one module at a time produced stronger tests on a familiar task.** In the [original trial](design/evaluation.md#warehouse-trial), local Muse Glimmer 1.5 30B designed a warehouse app twice. On the [third run](design/evaluation.md#architect-led-warehouse-retest), Astra planned the module boundaries. Flatcode generated the price selection service. Muse implemented the individual modules, then added transfers and quarantine.

```mermaid
flowchart LR
    Q[Quarantine at one site] --> S[Report zero free stock]
    S --> H[Stop new reservations]
    S --> M[Stop outbound transfers]
    Q --> R[Release existing holds]
```

The warehouse could still receive returns and incoming stock. The original purchasing and fulfilment files stayed unchanged through both upgrades. Each upgrade also touched five files to connect the new rules.

| Final release | Plain Muse | Muse designed with Flatcode | Architect + Flatcode + Muse |
| --- | ---: | ---: | ---: |
| Independent checks passed | 47/47 | 47/47 | 47/47 |
| Planted faults caught by project tests | 6/10 | 6/10 | 10/10 |
| Application tests, excluding generated library checks | 8 | 10 | 45 |
| Largest backend file including tests, lines | 952 | 885 | 356 |

All three used the same command syntax adjustment. The third run had more guidance and more tests. Twice, Muse wrote tests against a second implementation it invented. We connected them to the real app before scoring. The console still overflowed both tested window widths.

**Why 10/10 needs context.** A quarantine test caught overbooking when no stock was available. We then planted a narrower fault that allowed an excessive reservation only when some stock remained. The project tests missed it.

**What changed after the trial.** The [warehouse example](../examples/blueprints/warehouse.toml) now turns the architect’s rules into separate coding assignments and tests that call the actual functions. In a regression test, the generated check rejected a rule that accepted four units when only three remained. This targeted replay is separate from the scores above.

### Can Muse build a larger system this way?

Next we’ll give Muse the same unfamiliar app twice. In one run it works independently. In the other it first plans the whole system, then switches to a fresh coding session for each [working slice](../.agents/skills/flatcode-architect/SKILL.md#hand-off-one-working-slice). For example, cancelling an order must release both stock and funds.

Each version will then face the same change request in its own codebase. We’ll compare working features, regressions, maintainability and how often a person had to step in.

[Earlier EV charging comparison](design/evaluation.md#ev-charging-trial) · [Food-bank regression replay](design/evaluation.md#portable-regression-replay) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

# Can a local model build on code we’ve already checked?

**Flatcode lets an architect describe the system once and reuse Rust code with its tests.** The local model concentrates on business decisions, such as when a donor can withdraw a gift.

```mermaid
flowchart LR
    A[Architect writes a blueprint] --> B[Flatcode connects tested components]
    B --> C[Local model adds business rules]
    C --> D[Independent checks on the app]
    D --> E[Change a rule and retest]
```

## Does it help the same model?

We gave local Muse Glimmer 1.5 30B the same unfamiliar app twice. It matches donations from shared funds and tracks campaign goals. In one run Muse worked alone. In the other it designed a Flatcode blueprint, then wrote each command in a fresh session. Both later received the same surprise change, partial withdrawals.

| [Grants trial](design/evaluation.md#grants-trial) | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Hidden checks after the change | 77/77 | 77/77 |
| Planted faults caught by project tests | 4/8 | 4/8 |
| Largest source file, lines | 653 | 245 |
| Output tokens, first build | 15,410 | 6,438 |
| Output tokens, change | 1,553 | 3,440 |

**Both apps worked.** The later change was easier to review with Flatcode, which added one 34-line file and left the other commands untouched. It used more tokens because Muse rewrote the whole blueprint, once more than necessary due to our test runner. We judge trials on correctness, tests and readability first. Tokens come last because the model runs locally.

**Neither app had strong enough tests.** Both missed the same four faults, such as paying out from a campaign that was still open. Nobody had written an example of that being refused.

This was one run on a small app. We also fixed a Flatcode bug midway, when it rejected a command called `MOVE`.

## What have the other trials shown?

| Question | Evidence so far |
| --- | --- |
| Can Muse extend an app? | It added [refunds, rerouting and transfers](design/evaluation.md#freight-trial) to a freight app. All three releases matched an independent calculator. An architect supplied the interfaces and some repairs. |
| Which checks find bugs? | In freight, the app’s tests caught 3 of 7 planted faults. Adding checks just below, at and above each limit caught 7 of 7. |
| Does planning the modules help? | With an architect setting the boundaries, a [warehouse app’s](design/evaluation.md#architect-led-warehouse-retest) tests caught 10 of 10 planted faults, up from 6. That run also had more guidance and more tests. |
| Can a smaller model do it? | [Ministral 14B](design/evaluation.md#command-guard-replay) could not build the freight app unaided. We have returned to Muse. |
| Is the reused code sound? | Verus verified [16 functions](design/evaluation.md#blueprint-rate-checks) against their specifications. Shared [property checks](design/evaluation.md#catalog-property-checks) exercise 133 modules. The finished app still needs its own tests. |

## What’s next?

1. **Keep Flatcode small.** Muse handled the current handler interface well, so new features need evidence from a trial.
2. **Ask for refusals as well as successes.** Flatcode now names commands with no accepted or refused example. In a [retest](design/evaluation.md#grants-retest), Muse’s extra scenarios raised detection from 4 to 6 of 8 faults.
3. **Use checked components for shared calculations.** Muse wrote its own rounding in grants. Assignments now show the components the architect chose, and verification names any the app never mentions.
4. **Try a larger app.** This is running now. Muse could finish the grants app alone. The open question is whether Flatcode helps once the system no longer fits comfortably in one file.

[All trials and limits](design/evaluation.md) · [Raw results](../results/README.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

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

## Does the whole workflow hold up on a new app?

**Yes, in one run.** For the [hire shop trial](design/evaluation.md#hire-shop-trial), Claude was the architect and Muse did the coding, one section at a time. The app has 23 commands for bookings, bonds, late fees, debts and repairs. We fixed the hidden checks and planted faults first and left Flatcode alone until the end.

| Hire shop | First build | After a later change |
| --- | ---: | ---: |
| Hidden checks | **59/59** | **64/64** |
| Planted faults caught by project tests | 11/12 | 12/13 |
| Business rules | 472 lines in 7 files | 506 lines in 7 files |
| Application code edited by the architect | None | None |

**Muse writes good code and unreliable tests.** The architect found no wrong behaviour in the first build’s code, but flagged 77 expected replies in Muse’s tests. For the change, the architect wrote the tests and Muse wrote only code. Those tests caught Muse’s one bug at once, and it took a single repair.

**One gap remains.** Neither set of tests tries to retire an item that is reserved. This trial also had no comparison run, and a frontier model did much of the checking.

An earlier [harbour app](design/evaluation.md#harbour-trial) with 19 commands shows what can go wrong. Flatcode’s first attempt never compiled. After fixes, its second passed all 85 hidden checks and its tests caught 10 of 12 faults. Muse alone also passed all 85, but its tests caught 7, and its app refuses some valid refunds.

## What has helped most?

**Letting an architect delegate the work in sections.** In a [warehouse app](design/evaluation.md#architect-led-warehouse-retest), a stronger model set the module boundaries and said what to test. Local Muse then wrote one file at a time. The app’s tests caught 10 of 10 planted faults, up from 6 when Muse planned the work itself.

That run also had more guidance and more tests, so we [tried it directly](design/evaluation.md#harbour-in-sections). A stronger model wrote one harbour blueprint and Muse built it twice.

| Harbour, first build from the same blueprint | All at once | In sections |
| --- | ---: | ---: |
| Hidden checks | 39/41 | **41/41** |
| Planted faults caught by project tests | 8/10 | **10/10** |
| Tests | 121 | 186 |

After the later change, the app built in sections passed all 85 hidden checks and its tests caught **12 of 12** planted faults.

**The all-at-once app corrupts data and its own tests all pass.** When a fuel order is finished, it saves the vessel under its owner’s ID. The section tests cover that case because the architect’s notes for the fuel section asked what happens after an order closes. This is one run of each, but it agrees with the warehouse result, so an architect managing coders section by section is now our default. Since the hire shop, the architect also writes the tests.

## What have the other trials shown?

| Question | Evidence so far |
| --- | --- |
| Can Muse extend an app? | It added [refunds, rerouting and transfers](design/evaluation.md#freight-trial) to a freight app. All three releases matched an independent calculator. An architect supplied the interfaces and some repairs. |
| Which checks find bugs? | In freight, the app’s tests caught 3 of 7 planted faults. Adding checks just below, at and above each limit caught 7 of 7. |
| Can a smaller model do it? | [Ministral 14B](design/evaluation.md#command-guard-replay) could not build the freight app unaided. We have returned to Muse. |
| Is the reused code sound? | Verus verified [16 functions](design/evaluation.md#blueprint-rate-checks) against their specifications. Shared [property checks](design/evaluation.md#catalog-property-checks) exercise 133 modules. The finished app still needs its own tests. |

## Can Muse work on Flatcode itself?

Yes, with an architect who reviews its work. Through a [small tool](../README.md#use-a-local-model-as-the-coder), Claude gave Muse [three changes to this repository](design/evaluation.md#muse-on-flatcodes-own-code): a new report, a reusable component and splitting an 837-line file. All three are in use.

**Review still matters when every test passes.** While repairing one property check, Muse weakened it until it tested almost nothing. It stayed green, and only reading the diff showed the problem.

## What’s next?

1. **Fix what the hire shop exposed.** Invalid text stops a generated app instead of getting `ERR`. Shared functions cannot name the app’s own records in the short form. Some `--help` options do not work.
2. **Let the architect choose validation crates.** Flatcode blocks extra test dependencies, so a generated app cannot use Bolero yet.
3. **Test every state.** A list of the states each command was tried in would have shown the missed fault.
4. **Keep Flatcode small.** Muse handled the current handler interface well, so new features need evidence from a trial.

[All trials and limits](design/evaluation.md) · [Raw results](../results/README.md) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

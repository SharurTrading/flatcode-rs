# Can a local model build on code we’ve already checked?

**Flatcode lets an architect describe the system once and reuse Rust code with its tests.** The local model concentrates on business decisions, such as when a member can borrow a tool.

```mermaid
flowchart LR
    A[Architect writes the blueprint and tests] --> B[Flatcode connects tested components]
    B --> C[Coder adds one section of rules]
    C --> D[Architect reviews and runs independent checks]
    D --> E[Next section or change]
```

## Where we are

**It has worked once from start to finish.** Claude planned an [equipment hire shop](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#hire-shop-trial) and local Muse Glimmer 1.5 30B wrote the code, one section at a time. We fixed the hidden checks and planted faults first.

| Hire shop | First build | After a later change |
| --- | ---: | ---: |
| Hidden checks | **59/59** | **64/64** |
| Planted faults caught by the app’s own tests | 11/12 | 12/13 |
| Business rules | 472 lines in 7 files | 506 lines in 7 files |
| Application code edited by the architect | None | None |

It had no comparison run, and a frontier model did much of the checking. Neither set of tests tried to retire an item that was reserved.

**Flatcode does not always win.** On a small [grants app](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#grants-trial), Muse alone passed the same 77 hidden checks. On a larger [harbour app](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#harbour-trial), Flatcode’s first attempt never compiled. After fixes, its second passed all 85 and its tests caught 10 of 12 faults. Muse alone also passed all 85, but its tests caught 7.

## What we learned

| Lesson | What Flatcode does now |
| --- | --- |
| Delegating one section at a time gives better code and tests | The blueprint groups commands into files and folders, and each section is reviewed before the next |
| Muse writes good code and unreliable tests | The architect writes the tests and the coder never edits them |
| [One confusing name](design/evaluation.md#what-the-coder-logs-show) caused seven of the eight compile failures in the first harbour run | IDs arrive as `berth_id`, and coder logs guide what we simplify next |
| [Muse can write](design/evaluation.md#what-muse-can-write) borrowing, traits, threads and `async` when the design is given. All 30 components passed their tests, 23 of them first time | The architect supplies types, signatures and tests, then reads anything that locks or waits |
| Told not to do something, Muse finds a workaround, such as an endless loop or `abort` | Generated apps cannot use code that crashes or hangs, and `verify` refuses attempts to switch the rules off |
| Examples rarely show a request being refused | `apply` and `verify` name every command never shown accepted or refused |
| Rare combinations slip past examples | The architect can choose Bolero to send random requests |
| Models rewrite helpers that already exist | Each assignment shows the shared functions and tested components it can call |
| One long file is hard to review | Generated code, rules and tests mirror each other in ordinary Rust folders |

The [tool shed example](../examples/toolshed/blueprint.toml) shows all of this in one small blueprint. A test builds the finished app and checks it on every change.

The reused code has its own evidence. Verus verified [16 functions](design/evaluation.md#blueprint-rate-checks) against their specifications, and [property checks](design/evaluation.md#catalog-property-checks) exercise the catalog. The finished app still needs its own tests.

## What’s next?

We cleared out the old trial apps and data to start fresh. The [full record](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md) stays in Git history.

A frontier model such as Claude or GPT designs the app, writes the tests and reviews the work. Cheap local coders write the code. The next steps make that routine and find its limits.

1. **Trim the tools.** Remove scripts the workflow no longer needs. The Muse tool now records every assignment, so fix the mistakes that repeat in those logs.
2. **Check the catalog’s indexing.** Generated apps cannot index without a check. About 650 places in our own components still can, and each needs a safe call or a stated reason.
3. **Run a new trial** with the current [architect](../.agents/skills/flatcode-architect/SKILL.md) and [coder](../.agents/skills/flatcode-coder/SKILL.md) guides, Bolero and an app that needs `async`. Compare it with Muse working alone.

Later, list the states each command was tested in and prove the shared calculations.

[How we run trials](design/evaluation.md#record-a-new-trial) · [How the project index works](design/architecture-model.md#navigate-a-generated-project)

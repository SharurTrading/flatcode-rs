# Can a local model build on code we’ve already checked?

**Yes, when a strong model designs the app, writes the tests and reviews the work.**

## Where we are

The latest trial was a [courier relay](design/evaluation.md#courier-relay-trial), an `async` library with retries, timeouts and shutdown. We fixed the hidden checks and planted faults first.

| | Claude designs and tests, Muse codes, with Flatcode | Muse alone |
| --- | ---: | ---: |
| Hidden checks | **39/39** | 37/39 |
| Planted faults caught by the app’s own tests | **15/15** | 9/15 |
| Longest business file | 185 lines | 849 lines, about 350 of them tests |

Muse alone left an app that could freeze or crash, and its review of its own code missed both.

This was one run of each, and it does not separate Flatcode’s effect from Claude’s. On smaller apps Muse alone [passed the same hidden checks](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#grants-trial). We cancelled a build with Muse as the architect before it wrote any application code.

## What we learned

| Lesson | What we do now |
| --- | --- |
| Handing out one section at a time gives better code and tests | Each section is reviewed before the next starts |
| Muse writes [good code](design/evaluation.md#what-muse-can-write) and unreliable tests | The architect writes the tests and the coder never edits them |
| Told not to do something, Muse finds a workaround | `verify` enforces the rules and refuses attempts to switch them off |
| Models invent a value or quietly give up when something “can’t happen”, so a bug looks like success | The design rules the case out, or the code returns a named error. `verify` refuses the common shortcuts and the architect reviews the rest |
| Examples rarely show a refusal or a rare combination | Flatcode lists the gaps, and Bolero sends random requests |
| [One confusing name](design/evaluation.md#what-the-coder-logs-show) caused most early failures | We read the coder logs and fix the assignment first |
| Tests miss some mistakes in code that waits or locks | The architect reads that code line by line |

## What’s next?

1. **Use it on real work.** Build a feature of Flatcode itself this way, and have a person review the code.
2. **Fix what the logs repeat.** Simplify whatever causes the same mistake twice.
3. **Check the catalog’s indexing.** About 650 places in our components need a safe call or a stated reason.

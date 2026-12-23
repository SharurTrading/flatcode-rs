# Can a local AI build and maintain a delivery service?

We asked the same local model to build two Rust libraries for a refrigerated depot. Each had to track arrivals, assign vans and bill customers. Then we changed the rules for clinic deliveries and vans crossing depot boundaries. Each version had to maintain its own code.

**Both finished with the right answers on all 18 checks. Flatcode saved 32% of the model’s output during maintenance.** The assisted build needed a fresh conversation after repeated searches, and its tests missed one more planted bug. This was a supervised comparison.

```mermaid
flowchart TD
    A[Same depot rules] --> B[Empty Rust library]
    A --> C[Blueprint with six record types]
    B --> D[Muse writes all the Rust]
    C --> E[Muse chooses extra components]
    E --> F[Flatcode generates services and tests]
    F --> G[Muse writes business rules]
    D --> H[Update this library]
    G --> I[Update this library]
    H --> J[Independent checks and planted bugs]
    I --> J
```

| One paired trial | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Independent checks before → after changes | 16/16 → 18/18 | 16/16 → 18/18 |
| Planted bugs caught by the project's tests | 8/9 → 14/16 | 8/9 → 13/16 |
| Build output tokens | 21,134 | 20,028 |
| Maintenance output tokens | 7,555 | 5,165 |
| Total output including searches and retries | 28,689 | 25,193 |
| Model time | 21m 06s | 20m 58s |

The independent tests ask whether the software works. The planted bugs ask whether its own tests would warn the next developer. For example, assisted Muse tested van capacity near the largest possible load but missed a fault at the exact maximum.

## Did Muse find the right code?

Muse found [grouped totals](../catalog/rust/data/collections/grouping/saturating_totals.rs) and used it twice, for scanned cases and customer credits. It missed the [resource pool](../catalog/rust/data/optimization/allocation/best_fit_pool.rs) and searched the fleet for every load. It also chose a rounding helper that it first used incorrectly. Its tests caught the billing error.

**The clearest repeatable gain so far is scheduling.** For 2,048 loads that each depended on the previous one, the generated scheduler took 2.38 ms against 454.85 ms. It also won the [earlier Stageworks chain test](design/evaluation.md#stageworks-build-and-maintenance). Plain Muse was faster on depot intake and billing. These timings apply to individual operations.

## The two local models

Stock Muse Glimmer 1.5 30B ran both paths on a 32 GB M2 Max. In the [rental trial](design/evaluation.md#rental-build-and-maintenance), a smaller model, `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit`, suggested a lookup. This time Muse chose its own extra components. We trained neither model for this trial.

### What SQLite changed

The [project index](design/architecture-model.md#navigate-a-generated-project) caches source locations in SQLite. The editor can open a function and its tests together. That can replace repeated `grep` calls when the target is known. The depot trial measured the workflow as a whole. Generated libraries run independently of Flatcode.

## Can the model design its own app?

We gave Muse the rules for an art fair. It had to assign booths and calculate balances. It designed and built two apps from scratch with Flatcode. We split the rules into three assignments and changed when Muse saw component suggestions and how we explained the generated code.

| [Art-fair experiment](design/evaluation.md#art-fair-design-and-build) | Suggestions after first draft | Suggestions up front |
| --- | ---: | ---: |
| Design replies | 6 | 2 |
| Suggested helpers actually used | 0 of 2 | 2 of 2 |
| Independent checks before feedback | 126/126 | 125/126 |
| Output tokens through build | 13,490 | 17,635 |

The first app rewrote both helpers. The second used them and avoided an unnecessary scheduler, but vague feedback led to three rejected drafts. It accepted punctuation in zone names. We added a regression test and clarified the rule. Flatcode brought the failure and parser together, and Muse fixed it in one reply. The repaired copy passed 126/126.

**When should the small model ask for help?** In a separate [architecture trial](design/evaluation.md#architecture-specialist-trial), a confidence cutoff caught all four wrong answers. It also held back 15 correct ones. Of 48 requests, the model answered 24 correctly and passed 24 back to the architect. These were short, hand-written requirements.

## Can a fresh model session catch mistakes?

A stage planner passed all 84 project tests. We deliberately broke six business rules one at a time. **The original tests caught none.** We gave Muse the rules and function signature in a fresh session and reviewed its proposed tests before adding them.

The [first guarded pass](design/evaluation.md#cue-desk-regression-tests) caught five faults. It missed reversed queue order because only one cue spilled over. We asked for several items beyond the cutoff. The next suite caught all six. We rejected one of 37 proposals because it expected a search to find an outdated title. This was one supervised app, and we already knew the faults when refining the instructions.

## How many extra tests were worth keeping?

In a [growers’ auction](design/evaluation.md#growers-auction-test-selection), the original 23 tests caught seven of eight planted bugs. The missed bug could turn a huge bill into a small one. The existing test bought one crate, so it never overflowed when multiplying price by quantity.

A fresh session proposed 26 tests. We rejected one wrong answer. Flatcode tried the other 25 and **kept one extra test to catch all eight bugs**. It bought twelve crates, where the handling fee disappears and cannot mask the billing error. All 401 independent checks still passed. Other bugs could make different tests valuable.

## Will the coder use the generated code?

Muse rewrote part of the auction workflow even with a working example. For [parcel refunds](design/evaluation.md#parcel-refund-workflow-handoff), Flatcode connected the workflow first and handed Muse the agreed returns. All three attempts used that result and passed 332 independent checks. All three also needed help with their own tests. The last needed a small Rust lint fix too.

## Can a second session write the tests?

We split [water credits](design/evaluation.md#separate-coding-and-test-sessions) between two fresh Muse sessions. The coder used 596 output tokens and passed all 362 independent cases. The test writer used 3,654 output tokens. Nine of its eleven tests were accurate. Review caught two incorrect expected payouts. Writing the tests took most of the output, and checking the answers still needed oversight.

We then asked Muse to design [greenhouse admission scenarios](design/evaluation.md#greenhouse-admission-scenarios) and let an independent calculation supply the answers. Four selected tests caught eight of nine planted bugs. A reviewer added the missing case and caught the ninth. All 344 independent checks passed after integration fixes. This approach needs a trustworthy calculation and someone to check that each example exercises the intended rule.

**Can the blueprint supply the answers?** For tiered prices, yes. We changed the names, limits and rates from water credits to freight bills. The [blueprint calculation](design/evaluation.md#blueprint-rate-checks) matched separate calculations in all 1,362 cases. Both Rust apps passed those same cases. Verus also proved the Rust helper charges exactly the units inside one band and caps the total on overflow. A person still needs to check that the prices and rules are right.

**Can shared checks catch mistakes before code reaches an app?** In a [catalog pilot](design/evaluation.md#catalog-property-checks), random tests caught seven of nine planted bugs. Testing exact boundaries caught the two missed cases. Kani also verified 12 specific rules, including whether a job can finish by its deadline. These checks cover reusable code. Each app still needs tests for its own business decisions.

**What remains open.** We have repeated speedups on specific operations. We still need a fresh comparison where each path designs, builds and maintains its own app from the same rules, followed by a blind review of both codebases. Overall code quality remains an open question.

[Method, measurements and limitations](design/evaluation.md#cold-chain-build-and-maintenance) · [Earlier component benchmarks](design/evaluation.md#stageworks-replay)

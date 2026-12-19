# Can small coding models reuse Rust components on unfamiliar tasks?

**All eight assisted submissions combined components. The agents wrote 29.6% less caller code, but used 3.9% more output tokens.** Flatcode passed every check on 5 of 8 first builds against 3 of 8 with plain Rust. By the cutoff, 7 of 8 assisted submissions passed against all 8 plain submissions. Estimated cost per acceptance rose 29.0%.

**Shipyard** plans a refit, finds cycles, calculates slack and picks a critical chain. **Festival** checks equipment capacity, finds shared availability and suggests booking times. Independent authors wrote the briefs and hidden tests. An architect searched the existing catalog and prepared each library before coding. Agents could use any of the supplied operations.

## What passed without a repair?

| Model and workflow | First build passed hidden tests | First build passed all checks | Accepted | Faults caught by caller tests |
| --- | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 3/4 | 0/4 | 4/4 | 22/24 |
| Luna · Flatcode | 2/4 | 2/4 | 3/4 | 16/18 |
| Terra · plain Rust | 3/4 | 3/4 | 4/4 | 16/24 |
| Terra · Flatcode | 3/4 | 3/4 | 4/4 | 19/24 |

Each agent could run up to three builds. We replayed every saved build in isolation, checking formatting, caller tests, strict Clippy and independent tests (17 for Shipyard, 20 for Festival). Each assisted library also had to pass its own checks and replay. We introduced six faults per accepted submission. The independent tests caught all 90.

The missed cutoff came down to one test. Luna’s Festival implementation passed all 20 hidden tests, but its own test left out a valid slot from 0 to 2. Luna changed the expectation after its third build. A separate check confirmed the fix. The run stays in the costs and counts as a failure.

Sol reviewed the visible commands, code changes and diagnostics. Four of Luna’s eight runs had incorrect test expectations. In one Shipyard run, Luna’s own tests also exposed a real bug when the requested work was empty.

## What did the coding agents spend?

| Model and workflow | Caller lines | Uncached input | Cached input | Output | Est. USD | Per acceptance |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 1,098 | 87,785 | 503,496 | 56,631 | $0.042129 | $0.010532 |
| Luna · Flatcode | 756 | 105,762 | 923,011 | 60,201 | $0.049907 | $0.016636 |
| Terra · plain Rust | 714 | 28,409 | 160,917 | 9,281 | $0.082860 | $0.020715 |
| Terra · Flatcode | 520 | 36,095 | 273,988 | 8,284 | $0.091214 | $0.022804 |

Terra used **10.7% fewer output tokens** with Flatcode. Its extra cached input alone cost an estimated $0.00565, more than the $0.00499 saved on output. Luna used **6.3% more output**. Luna with Flatcode cost 19.7% less per acceptance than plain Terra, with one fewer accepted submission.

Seven assisted agents ran 26 commands to list or read dependency files. The eighth reported implementing timing locally because the handoff omitted the order of overflow errors. The [trial catalog](https://github.com/SharurTrading/flatcode-rs/tree/80786ca622360f79b03061be2c0968aa56909c21/catalog) stayed fixed. We’ve since documented and tested that order. The counters measure whole runs, so we can’t assign an exact cost to source inspection.

Each row totals four runs including retries. Lines exclude tests, comments, blank lines and dependencies. Final CLI counters separate cached input from the rest. Output includes reasoning once. [Standard short-context API rates](https://developers.openai.com/api/docs/pricing) per million uncached input, cached input and output tokens were $0.10, $0.01 and $0.50 for Luna and $1, $0.05 and $5 for Terra. Estimates exclude setup, discovery, assembly, grading and review.

## What did Flatcode replace?

Terra’s first Shipyard pair passed all 17 hidden tests immediately. Both had to find every prerequisite for the requested repairs. The plain implementation used a stack and a set of visited tasks.

```rust
let mut closure = BTreeSet::new();
let mut stack = requested.to_vec();
while let Some(id) = stack.pop() {
    if closure.insert(id) {
        stack.extend(&catalog[&id].prerequisites);
    }
}
```

With Flatcode, Terra called [dependency_slice](../catalog/rust/data/graphs/dependencies/dependency_slice.rs) after validating the catalog.

```rust
let graph =
    dependency_slice(&requires, requested.iter().copied()).expect("validated references");
```

The caller still chose the critical chain and applied the deadline rule. Using five components cut the implementation from 175 to 115 lines. The agent also read library source. Its full run used 2,078 output tokens against 2,065 with plain Rust.

### How fast was the finished planner?

On a chain of 512 one-hour tasks, the four assisted planners took a median **1.39 ms** against **0.43 ms** for plain Rust. Three assisted planners requested layers, windows and slack separately. Those operations repeat graph traversals. On a 512-task cycle the medians were closer at 0.294 ms and 0.265 ms respectively.

This diagnostic used Rust 1.100.1 release builds on an Apple M2 Max. We checked answers first and took the median of three rounds of nine warmed calls per program, then the median across programs. These timings cover two graph shapes.

## How we kept the runs separate

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) tried each workflow twice per task, reversing launch order. We used fresh Codex CLI processes and projects outside the repository. Before each start, a sandbox check confirmed access to the project brief and denied 22 reads covering Flatcode, session data, hidden tests or sibling projects. Plain projects had no dependencies.

We restarted all conditions after a shell error and counted five preliminary starts separately. One agent removed a generated lockfile. We recreated it offline from unchanged manifests and verified it matched the other identical projects before grading. The [previous experiment](https://github.com/SharurTrading/flatcode-rs/blob/80786ca622360f79b03061be2c0968aa56909c21/docs/proof-of-concept.md) used different tasks and shared workspace instructions. These 16 runs test prepared libraries on two tasks. They do not establish results for autonomous discovery or local models.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

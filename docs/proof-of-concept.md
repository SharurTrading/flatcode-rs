# Can a simpler API make small coding models cheaper?

**On Shipyard, two operations cut output by 28.2% and estimated coding cost by 17.7% against plain Rust.** All four assisted callers and all four controls passed. This is one task with two runs per model. The broader two-task trial still cost more with Flatcode.

## What changed?

Shipyard asks an agent to plan repairs, identify cycles, calculate available time and choose a critical chain. The original Flatcode library exposed five operations. The new version [selects the requested work](../catalog/rust/data/graphs/dependencies/dependency_slice.rs) and [calculates layers, timings and slack together](../catalog/rust/data/graphs/timing/task_schedule.rs).

| Shipyard workflow | First build clean | Accepted | Caller lines | Output tokens | Estimated USD |
| --- | ---: | ---: | ---: | ---: | ---: |
| Plain Rust | 1/4 | 4/4 | 859 | 32,004 | $0.062267 |
| Five operations | 2/4 | 4/4 | 529 | 30,241 | $0.067734 |
| Five with revised handoff | 0/4 | 4/4 | 553 | 25,289 | $0.070436 |
| Two with revised handoff | 2/4 | 4/4 | 495 | 22,980 | $0.051240 |

The revised handoff tells agents to use the supplied contracts and open source when a detail is missing. It also specifies timing error order. With five operations, the agents still issued 14 commands to inspect dependencies. With two they issued two. All four callers used both operations.

## What did each model spend?

| Shipyard runs | Uncached input | Cached input | Output | Estimated USD | Caller tests caught |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 48,274 | 272,868 | 27,542 | $0.021327 | 12/12 faults |
| Luna · two operations | 33,175 | 251,459 | 19,556 | $0.015610 | 12/12 faults |
| Terra · plain Rust | 14,195 | 88,693 | 4,462 | $0.040940 | 8/12 faults |
| Terra · two operations | 14,750 | 75,192 | 3,424 | $0.035630 | 9/12 faults |

Both Terra callers using two operations passed on their first build. Both Luna callers needed a second build. One fixed a test that accidentally defined the missing prerequisite. The other added explicit types for duplicate detection. The independent tests caught every injected fault in these eight programs.

## What did the agent write?

Terra used a stack and a set to select work in plain Rust.

```rust
let mut closure = BTreeSet::new();
let mut stack = requested.to_vec();
while let Some(id) = stack.pop() {
    if closure.insert(id) {
        stack.extend(&catalog[&id].prerequisites);
    }
}
```

With Flatcode, Terra validated the catalog and called the supplied function.

```rust
let selected = dependency_slice(&requires, requested.iter().copied())
    .expect("catalog references validated");
```

The caller supplied durations, translated scheduling errors, chose a critical chain and applied the deadline. This pair went from 175 to 114 implementation lines and from 2,065 to 1,698 output tokens.

## How fast was the finished planner?

On a chain of 512 one-hour tasks, median runtime fell from 1.384 ms with the original five operations to 0.504 ms with two. Plain Rust took 0.425 ms. On a 512-task cycle the combined operation was slower at 0.410 ms against 0.300 ms originally and 0.261 ms for plain Rust.

We checked answers before timing Rust 1.100.1 release builds on an Apple M2 Max. We took the median of three rounds of nine warmed calls per program, then the median across four programs per workflow.

## Does it generalize?

The [original 16-run comparison](https://github.com/SharurTrading/flatcode-rs/blob/db83e778f00019ec5e632e9e955b901dc59ba9f8/docs/proof-of-concept.md) also included Festival, a booking and equipment capacity problem. Flatcode passed 7/8 against 8/8 for plain Rust and cost 29.0% more per acceptance. Repeating all eight assisted runs with revised handoffs yielded 8/8 passes and 11.7% fewer output tokens than plain Rust. Estimated cost was still 5.4% higher. Only Shipyard got the two-operation experiment.

Independent authors prepared the briefs and hidden tests. An architect selected components before coding. Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) worked outside the repository in fresh projects. Sandbox probes checked that the repository, other submissions, sessions and hidden tests were inaccessible. Plain projects had no dependencies. The repeats reused the original controls. Cache state varied.

Each run allowed three builds. Acceptance required formatting, caller tests, strict Clippy, independent checks (17 for Shipyard, 20 for Festival) and library tests and replay where applicable. Each accepted caller faced six injected faults. The final catalog reclassified scheduling as a function. We reassembled it and verified unchanged handoffs, sources and caller results.

Totals include repairs. Lines exclude tests, dependencies, comments and blanks. Final CLI counters include reasoning once in output. [Standard API estimates](https://developers.openai.com/api/docs/pricing) use $0.10, $0.01 and $0.50 per million uncached input, cached input and output tokens for Luna and $1, $0.05 and $5 for Terra. They exclude discovery, assembly, grading and review.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

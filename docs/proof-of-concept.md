# Can agents find the right Rust components on their own?

**Recommendation — pause catalog expansion.** Three models each built the same registry tool in plain Rust and with Flatcode. [Earlier runs](https://github.com/SharurTrading/flatcode-rs/blob/1f2467190cc23b31bacd0bdbc26899a79d7f0220/docs/proof-of-concept.md) supplied components or a search phrase. This time agents chose their own words.

The planner decides which checks to rerun after a change, explains why and estimates completion time. We chose a task relevant to the new scheduler and withheld the fixtures and component names from the agents. Two hidden tests used all 540 modules and 383 direct dependencies from the starting catalog with synthetic timings and receipts. We independently enumerated paths to calculate the expected schedules. Other tests covered invalid references, exact cycle membership, cached inputs, overflow and an 8,192-node chain.

## Results

| Run | Hidden | Builds | Caller lines | Uncached input | Cached input | Output | Est. USD | Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain | 15/15 | 2 | 263 | 20,173 | 185,698 | 13,656 | $0.010702 | 267s |
| Luna · Flatcode | 13/15 | 2 | 161 | 24,256 | 267,016 | 14,931 | $0.012561 | 301s |
| Terra · plain | 15/15 | 1 | 215 | 7,643 | 64,797 | 2,514 | $0.023453 | 57s |
| Terra · Flatcode | 15/15 | 2 | 164 | 8,415 | 129,360 | 2,529 | $0.027528 | 62s |
| Sol · plain | 15/15 | 1 | 215 | 14,440 | 110,572 | 8,612 | $0.126057 | 183s |
| Sol · Flatcode | 15/15 | 1 | 161 | 13,676 | 202,564 | 5,705 | $0.104658 | 134s |

**Plain Rust passed 3/3 submissions. Flatcode passed 2/3.** Only Sol improved on both output (33.8% less) and estimated cost (17.0% less) while passing on its first build. Flatcode cost 17.4% more for each of Luna and Terra. Assisted callers wrote 29.9% fewer implementation lines overall and used 6.5% fewer output tokens. After including the failed submission, estimated spend per accepted solution rose 35.5% from $0.0534 to $0.0724.

Both conditions set before launch failed. Assisted Luna had to use a component, pass hidden tests on its first build, finish cleanly in no more builds than plain Terra and cost at least 25% less. We also required two of three models to improve with Flatcode without reducing overall acceptance. An improvement meant an accepted solution using a component that either rescued a failed run or cost less with no extra builds.

## Why the result changed

None of the first three suggestions shown to each model included [the combined scheduler](../catalog/rust/data/graphs/planning/change_schedule.rs). It ranked fourth for Luna, 32nd for Terra and 14th for Sol. Luna chose the general task scheduler, Terra chose cycle detection and Sol chose strongly connected components. Each implemented part of the scheduling logic itself.

**Since the trial**, a [local replay](../tests/discovery.rs) of those same searches puts the scheduler first for Luna, first for Terra and second for Sol. The [new record API](../README.md#ask-for-a-snippet) also builds the graph from caller records. These are changes to discovery and integration. The six runs above remain the last measurements of cost and correctness.

Luna used a general scheduler on the whole catalog before filtering it to the work actually due. Two cases reported overflow from cached work. All 13 of Luna’s own tests passed, including one that explicitly expected that behavior. The brief required global validation and described cached work as complete at time zero. This wording left room for confusion. The hidden tests applied timing overflow only to jobs due to run.

Terra’s plain implementation included this traversal to identify cycle members. It also performed a redundant first traversal, which inflates the line comparison.

```rust
        let mut component = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            component.push(id);
            for &next in &consumers[&id] {
                if seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        if component.len() > 1 || inputs[&root].contains(&root) {
            cyclic.extend(component);
        }
```

Terra with Flatcode used [one checked operation](../catalog/rust/data/graphs/cycles/cycle_members.rs). Its extra build fixed an ambiguous integer type in its own timing code. In this trial, `app_components` was Rust source generated inside the test project. The newer [single-file export](../README.md#ask-for-a-snippet) skips that local crate and was not part of these measurements.

```rust
let cycles = app_components::cycle_members::cycle_members(&inputs);
if !cycles.is_empty() {
    return Err(Problem::Cycle(cycles.into_iter().collect()));
}
```

As a separate diagnostic, we injected six faults per accepted submission. Both Sol suites and plain Luna caught all six. Each Terra suite caught four. The independent tests caught all 30. These samples say nothing about defects outside those cases.

## What the numbers cover

One hosted run per cell used `gpt-6-luna` at max effort, `gpt-6.1-terra` at medium and `gpt-6.2-sol` at high. Each had an isolated project and up to three builds with no hidden feedback. Acceptance required formatting, caller tests, strict Clippy, all 15 hidden checks and replay of installed libraries. Lines exclude dependencies, tests, comments and blanks.

The context and verification scripts lacked execute permission in all six projects. Agents inspected the public context wrapper despite instructions to leave wrappers alone. They could use a shell for verification. The totals include recovery overhead. Up to three sessions ran concurrently. Cache state varied. This small trial measures one task and cannot establish repeatability.

[Standard short-context API estimates](https://developers.openai.com/api/docs/pricing) count uncached input, cached input and output once, including repairs and reasoning. Rates per million in that order were $0.10/$0.01/$0.50 for Luna, $1/$0.05/$5 for Terra and $2/$0.10/$10 for Sol. Estimates exclude catalog development, grading and review.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

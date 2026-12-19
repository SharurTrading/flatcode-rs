# Can small models combine reusable Rust components?

**The agents wrote 28.2% less caller code and used 8.4% fewer output tokens with Flatcode.** Both workflows passed all checks on 4 of 8 first builds and finished 8 of 8 within budget. Estimated coding cost fell 3.2%.

We repeated two Rust tasks with fresh agents. **Relief** chooses deliveries under a fuel budget. **Meter** finds sustained usage spikes despite resets and gaps in readings. In the [previous trial](https://github.com/SharurTrading/flatcode-rs/blob/9fb154d982d0d14d61de81f4c7772a06060bb63d/docs/proof-of-concept.md), 3 of 8 assisted submissions used a component and none combined two. After we clarified units and matched operations to the workload, **all eight reused code**. Luna combined both supplied components in all four runs. Terra used one each time.

These tasks informed the changes. We kept the original briefs, hidden tests and search queries. An architect selected and assembled the libraries before coding. This measures reuse on familiar tasks. Independent discovery, new tasks and local models remain untested in this comparison.

**What could the agents see?** All 16 sessions started in the Flatcode workspace with its `AGENTS.md` instructions. They worked in separate temporary Rust projects on the same machine, without filesystem isolation. The recorded tool calls show no reads of repository examples or catalog files. The eight plain projects had zero dependencies. Only the assisted projects received a library and examples. The [trial revision](https://github.com/SharurTrading/flatcode-rs/tree/4b51903ce175629321791e9be093fbbb97edc93a) predates review fixes to example imports and the all-pairs description.

## What passed on the first build?

| Model and workflow | Hidden tests on first build | All checks on first build | Accepted by cutoff | Faults caught by caller tests |
| --- | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 2/4 | 2/4 | 4/4 | 22/24 |
| Luna · Flatcode | 3/4 | 2/4 | 4/4 | 21/24 |
| Terra · plain Rust | 4/4 | 2/4 | 4/4 | 19/24 |
| Terra · Flatcode | 4/4 | 2/4 | 4/4 | 20/24 |

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) each tried both workflows twice per task, reversing the starting order. We replayed each distinct revision in isolation against 16 hidden tests per task, caller tests, formatting and strict Clippy. Tests and Clippy each counted toward a six-command limit. All eight libraries passed their own tests and replay.

Every Relief planner passed immediately. Every Meter submission needed a repair. Terra passed the behavior tests each time but hit Clippy warnings. Luna had three compile failures and one mistaken test expectation after a meter reset. Plain Rust needed six revisions and Flatcode five. We then injected six faults per submission. Caller tests caught 41 of 48 in each workflow. Independent tests caught all 96.

## What did the coding agents spend?

| Model and workflow | Caller lines | Uncached input | Cached input | Output | Est. USD | Per acceptance |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 451 | 44,012 | 489,913 | 38,670 | $0.028635 | $0.007159 |
| Luna · Flatcode | 278 | 46,291 | 521,241 | 35,567 | $0.027625 | $0.006906 |
| Terra · plain Rust | 343 | 14,806 | 244,424 | 6,628 | $0.060167 | $0.015042 |
| Terra · Flatcode | 292 | 16,372 | 247,765 | 5,922 | $0.058370 | $0.014593 |

Flatcode reduced output by **8.0% for Luna** and **10.7% for Terra**. The effect depended on the task. Relief used 24.4% fewer output tokens while Meter used 10.2% more. Luna with Flatcode cost 54.1% less per accepted submission than Terra with plain Rust, but used more output tokens and passed fewer first-build behavior checks.

Each row totals four runs including retries. Caller lines exclude tests, dependencies, blank lines and comments. Agent counters separate cached and uncached input. Output includes reasoning once. The extra 38,514 input tokens across assisted runs offset part of the output savings.

[Standard API rates](https://developers.openai.com/api/docs/pricing) per million uncached input, cached input and output tokens were $0.10, $0.01 and $0.50 for Luna and $1, $0.05 and $5 for Terra. All requests used short context with zero cache writes. Estimates exclude design, component selection, assembly, grading and review.

## Which code stays with the agent?

Luna’s first Meter pair passed the same 16 hidden tests. In plain Rust, the caller had to start, extend and finish incidents. The full implementation took 112 lines. Inside the loop, Luna checked whether each qualifying period continued the current incident.

```rust
let qualifies = period.reset_count == 0 && period.total_usage >= rules.high_usage_threshold;
let continues_run = current_run.as_ref().is_some_and(|run| {
    qualifies && run.last_period.checked_add(1) == Some(period.period_index)
});
```

With Flatcode, [counter periods](../catalog/rust/data/measurements/resampling/period_counter_totals.rs) supplied totals and zero-based indices. [Consecutive runs](../catalog/rust/data/measurements/quality/threshold_runs.rs) handled gaps and minimum length. The caller specified which periods qualified, chose the earliest peak and built the report in 63 lines. This excerpt shows the eligibility rule.

```rust
consecutive_runs(&periods, rules.minimum_run, |period| {
    (period.total_usage >= rules.high_usage_threshold && period.reset_count == 0)
        .then_some(period.period_index)
})
```

## Did the right search make a difference?

In the previous trial, one agent ran a separate route search for every destination. This time all four assisted planners called [weighted distances](../catalog/rust/data/graphs/routing/weighted_distances.rs) once per depot.

For 512 distinct destinations, computing the costs alone took **14.6 µs** with one search and **3.41 ms** with 512 [route searches](../catalog/rust/data/graphs/routing/weighted_route.rs) that also built paths. The complete planners were much closer. Median time was **13.7 µs with Flatcode** and **14.5 µs with plain Rust**. The plain implementations also computed all distances in one search.

We checked the answers on a directed chain of 2,048 unit-cost roads with a fuel budget of 16 and unit impact per request. We took the median of three rounds of 21 warmed calls, then the median across four planners per workflow. These local release timings on an Apple M2 Max with Rust 1.100.1 describe this workload only.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

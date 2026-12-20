# Can Luna reuse ordinary Rust files?

**Luna found, copied and used the right file unchanged on all three tasks.** It wrote 77% fewer lines of application code than plain Luna. The [pilot targets](design/evaluation.md#decide-what-to-change) still require stronger first builds, fault detection and cost per acceptance.

We gave hosted Luna at max effort a [read-only folder](https://github.com/SharurTrading/flatcode-rs/tree/dd35fa7641d53ceec3cc6404ca984e5ddd67f50d/references) with 12 existing Rust implementations and their tests. The only addition to the plain Rust prompt was this instruction.

> The read-only Rust reference library is in `../references`. Look there for reusable operations using ordinary file tools. If a file fits, copy it unchanged into src under a business name and use it privately. Keep application rules in your own code. Work silently and summarize once.

| Three registry tasks | Plain Rust | Flatcode CLI | Reference files |
| --- | ---: | ---: | ---: |
| First builds passing all checks | 3/3 | 1/3 | 2/3 |
| Final independent cases passed | 39/39 | 39/39 | 39/39 |
| Accepted submissions | 3/3 | 2/3 | 3/3 |
| Unchanged components used | — | 1/3 | 3/3 |
| Faults caught by caller tests | 18/18 | 17/18 | 16/18 |
| Caller implementation lines | 411 | 270 | 93 |
| Input tokens (cached subset) | 684,088 (607,261) | 1,088,127 (994,194) | 1,220,104 (1,117,885) |
| Output tokens | 33,891 | 47,053 | 35,014 |
| Estimated spend | $0.03070 | $0.04286 | $0.03891 |
| Cost per acceptance | $0.01023 | $0.02143 | $0.01297 |

![Output by method. Files saved 3,181 non-reasoning output tokens versus plain Rust but added 4,304 reasoning tokens.](../.github/assets/reference-output.svg)

## What changed in the code?

The plain planner built its own graph, found cycles and scheduled healthy components in 195 lines. Its entry point included these calls.

```rust
let graph = graph::DependencyGraph::from_rows(rows);
let cycle_members = graph.cycle_members();
let blocked = collect_causes(&graph, &cycle_members);
let waves = schedule(&graph, &blocked);
```

The CLI run missed the planner. With files, Luna found [partial_plan.rs](../references/src/graphs/partial_plan.rs), copied it as `validation_graph.rs` and wrote 20 lines. The caller decided which components were live.

```rust
let requires: BTreeMap<_, BTreeSet<_>> = rows
    .iter()
    .filter(|component| !component.retired)
    .map(|component| (component.id, component.requires.iter().copied().collect()))
    .collect();
```

Luna fixed two import paths after the first build. Its fallback for an unexpected planning error silently returns no waves. We kept this candidate out of production.

The receipt report fell from 55 to 28 lines and the catalog browser from 161 to 45. Their caller tests missed reversed result order and an unwanted zero-count facet, respectively. The independent checks caught both.

After the trial, a private project compiling all 12 files exposed an unused helper in prefix suggestions. The [current library](../references/README.md) keeps that helper for tests only. None of the three submissions used that file.

## How much confidence should we have?

One Sol reader reviewed randomized source without condition labels. It answered 15/15 questions in both groups and scored naming, rule placement, separation and tests at 23/24 for files and 20/24 for plain Rust. Code can reveal reuse. An earlier reader gave those same plain submissions 23/24.

[Per-run data](../.github/assets/reference-runs.csv) combines three new runs with the [previous six](https://github.com/SharurTrading/flatcode-rs/blob/76e8cf7ac68e64d542200b026bbfcf1bc91456e5/docs/proof-of-concept.md). Each had 15 minutes, pseudocode first, offline tools and an isolated library. We reused the briefs, hidden tests and six faults per task. Acceptance required passing format, strict Clippy, caller and independent tests, preserving checks and leaving any reused file intact. Caller lines exclude the starter, copied files, tests, comments and blanks.

Estimates use the [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) pilot rates of $0.10/$0.01/$0.50 per million fresh input, cached input and output tokens. Output includes reasoning once. All attempts count. Preparation, review and local compute are excluded.

**Keep this experiment small.** Cost per acceptance was 26.7% above plain Rust, beyond our 10% margin. Each condition ran once per task. We chose the 12 files knowing the tasks. The CLI searched 545 entries. The results cannot separate the effect of file browsing from the smaller selection.

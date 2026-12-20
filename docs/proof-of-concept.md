# Does Flatcode help Luna write more maintainable Rust?

**Luna separated business rules from algorithms more clearly with the [index](../references/INDEX.md). Its application tests were weaker.** All three indexed solutions passed the independent behavior cases. One missed a broken search rule. We have yet to compare them with a frontier implementation or see a human maintain them.

## What an engineer inherits

Two runners may report the same result. At the latest revision, a change in outcome or digest creates a dispute. In plain Rust, Luna put the comparison inside `LatestRevision::observe`, called from a hash map update.

```rust
if receipt.passed != self.passed || receipt.digest != self.digest {
    self.disputed = true;
}
```

With [the reference](../references/src/revisions/latest_consensus.rs), Luna chose what counts as agreement directly in the report.

```rust
let (latest, disputed) = receipt_consensus::latest_consensus(
    &matching,
    |receipt| receipt.component,
    |receipt| receipt.revision,
    |receipt| (receipt.passed, receipt.digest.as_str()),
);
```

Both versions express the rule. The second puts the three decisions together, but a reader still needs the helper's contract to understand ties. Across the three projects, plain Rust delivered 862 lines under `src/`. Indexed Rust delivered 2,231, including 1,717 copied lines. These totals include starter code, tests, comments and blanks. The smaller amount Luna wrote hides how much code a team takes on.

One Sol reader reviewed nine submissions with method labels hidden. Each category was worth two points per task.

| Reader judgment | Plain Rust | Files | Indexed files |
| --- | ---: | ---: | ---: |
| Naming | 5/6 | 6/6 | 6/6 |
| Rule placement | 5/6 | 6/6 | 6/6 |
| Separation of concerns | 3/6 | 5/6 | 6/6 |
| Tests | 6/6 | 5/6 | 4/6 |

The reader answered all 15 factual questions per method. The tasks supplied the public names, so the naming scores tell us little about designing a business API from scratch. The indexed planner buried a retired prerequisite in a large fixture. The receipt suite combined three disagreement rules in one test. The [next experiment](design/evaluation.md#design-for-the-next-maintainer) asks an engineer to assess the whole project and a fresh maintainer to change a rule.

## Checks and effort

| Three registry tasks | Plain Rust | CLI | Files | Indexed files |
| --- | ---: | ---: | ---: | ---: |
| First builds passing all checks | 3/3 | 1/3 | 2/3 | 1/3 |
| Final independent cases passed | 39/39 | 39/39 | 39/39 | 39/39 |
| Accepted submissions | 3/3 | 2/3 | 3/3 | 3/3 |
| Unchanged components used | — | 1/3 | 3/3 | 3/3 |
| Original faults caught by caller tests | 18/18 | 17/18 | 16/18 | 18/18 |
| Supplemental faults caught | 9/9 | Unrun | 8/9 | 8/9 |
| Caller implementation lines | 411 | 270 | 93 | 88 |
| Input tokens | 684,088 | 1,088,127 | 1,220,104 | 1,048,431 |
| Cached input subset | 607,261 | 994,194 | 1,117,885 | 975,112 |
| Output tokens | 33,891 | 47,053 | 35,014 | 31,393 |
| Estimated spend | $0.03070 | $0.04286 | $0.03891 | $0.03278 |
| Cost per acceptance | $0.01023 | $0.02143 | $0.01297 | $0.01093 |

![Total output tokens across three tasks, with reasoning included once.](../.github/assets/reference-output.svg)

## What changed?

All three [earlier file runs](https://github.com/SharurTrading/flatcode-rs/blob/64a8c34186059ffa1ea63e9b29e4442a5f422ace/docs/proof-of-concept.md) listed files. None opened the README. We moved the list to a [short index](https://github.com/SharurTrading/flatcode-rs/blob/a2b4659c7e0660236f2b7b24325d4ed8b12582f6/references/INDEX.md) with Rust entry points, import and test guidance. We pointed Luna directly to it. Each run read the index and opened only the matching implementation. The planner got its import right on the first try.

All three indexed submissions passed the independent behavior checks on their first build. The receipt agent had to correct its own test fixtures and expectations. The browser agent fixed a Clippy warning in its filter.

## What the fault scores hide

We deliberately changed public outputs and checked which errors the caller tests detected. The original browser suite checked only the total for a query with no matches. The indexed caller checked the entire response, catching an unwanted tag with a zero count.

```rust
// Earlier caller
assert_eq!(catalog.report("old", &[], 0, Size::MAX).total, 0);

// Indexed caller
assert_eq!(catalog.report("pastry", &[], 0, Size::MAX), Results::default());
```

Two gaps remained.

- **Ordering.** One fault reversed both passing and failed receipt lists. The indexed caller caught it. When we reversed each list separately, its tests caught only the reversal of the failed list. The plain suite caught all three reversals.
- **Combined filters.** The indexed browser tests let a search ignore every word after the first. The original independent tests missed that too. A separate test searched for two words where several rows matched the first word. We used that extra independent check for all three supplemental browser comparisons.

Adding one focused test to each affected caller caught the remaining errors in separate replays. These additions earn no trial credit. We clarified the [current index](../references/INDEX.md) afterward.

## Limits

[Per-run measurements](../.github/assets/reference-runs.csv) include three new hosted [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) max runs and nine historical runs. Each had 15 minutes, pseudocode first, isolated offline tools and the same hidden cases. We checked formatting, strict Clippy, caller tests, independent behavior and unchanged copies. Caller lines exclude starter code, copies, comments, blanks and tests. Pilot estimates use $0.10/$0.01/$0.50 per million fresh input, cached input and output tokens. All attempts count. Setup, grading and local compute are excluded.

The reader scores are subjective and source structure can reveal the method. We chose 12 files from 545 knowing the tasks and designed guidance after seeing earlier failures. One run per condition cannot isolate the index’s effect or predict performance on new tasks. Estimated indexed spend rose 6.8% over plain Rust, within the pilot margin. First builds and fault detection still missed the [quality targets](design/evaluation.md#decide-what-to-change).

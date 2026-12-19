# Does a bigger catalog save an agent work?

**The brief mattered more than the catalog size in this trial.** Luna and Terra built two Rust features. Dispatch selects a ranked page of jobs. Calendar finds shared openings and identifies invalid intervals. With 506 modules and the original instructions, neither agent chose the combined component for either task. Four fresh runs added two sentences.

> Describe the whole operation, including the rules that distinguish a fit. If a result falls short, retry with the missing behavior or inspect an alternative.

All four found and used the combined component without being given its name.

## How much Rust did they write?

Each cell shows **implementation tokens / total source tokens** across the two tasks. Total source includes caller tests.

| Hosted model | Plain Rust | 256 modules | 506 modules | 506 with revised brief |
| --- | ---: | ---: | ---: | ---: |
| Luna, max | 742 / 1,927 | 497 / 2,013 | 482 / 2,352 | 386 / 2,157 |
| Terra, medium | 608 / 1,523 | 478 / 1,439 | 508 / 1,470 | 357 / 1,346 |

**All 16 submissions passed their ten hidden behavior checks, formatting and strict Clippy.** Fifteen also supplied the requested caller tests. Plain Luna omitted the Calendar tests. We kept that incomplete submission in the totals. Eleven of twelve assisted submissions imported components. All eleven libraries replayed successfully.

With the revised brief, Luna wrote 48% less implementation code than in plain Rust and 12% more total source, with ten tests versus seven. Terra wrote 41% less implementation code and 12% less total source, with five tests in both runs.

**We saw no overall cost saving.** Counting source and manifest additions at build snapshots, CLI commands and responses, estimated cost rose 56–61% for Luna and 19–23% for Terra at output prices of 5–10 times input. Luna spent 745 tokens on CLI commands and received 925. Terra spent 136 and received 520. Retries count. Reasoning, file reads, other tool traffic, edits between builds and actual bills are unmeasured.

## What changed in Dispatch?

When revisions tie, the later update wins. Here is Terra’s plain Rust loop for that step.

```rust
let mut latest: HashMap<u64, &DispatchUpdate> = HashMap::new();
for update in updates {
    latest
        .entry(update.job_id)
        .and_modify(|current| {
            if update.revision >= current.revision {
                *current = update;
            }
        })
        .or_insert(update);
}
```

With the revised brief, [one composition](../catalog/rust/data/records/resolution/latest_ranked_slice.rs) also checks for overflow, filters the winners, ranks them and slices the page. The caller still decides which jobs qualify and how urgency and due time affect priority.

```rust
let page = latest_ranked_slice(
    updates,
    |update| update.job_id,
    |update| update.revision,
    eligible,
    |update| (update.urgency, Reverse(update.due_minute)),
    offset,
    limit,
)
.map_err(|_| DispatchError::PageRangeOverflow)?;
```

## Did the larger catalog hurt search?

On [87 saved searches](../tests/fixtures/discovery.tsv), first-place hits rose from 82 to 83. All 87 stayed in the top three. Median release CLI time including startup rose from 7.8 to 11.5 ms on one Apple Silicon Mac over three rounds. The same 87 single-query `--find` responses grew from 12,971 to 12,992 tokens in total.

On [36 design cases](../tests/fixtures/coverage.tsv), the catalog covered 6 before and 32 after. All 32 ranked first. We used those cases during development. On 24 fresh queries worded independently by Terra, the expanded catalog covered all 24 but ranked the target first only 16 times and in the top three 21 times. The misses concerned cycle members, stale heartbeats and duplicate IDs.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

We ran each condition once per task with hosted `gpt-6-luna` and `gpt-6.1-terra`, identical caller types and up to five non-format builds. Counts use `o200k_base` on final feature files, excluding the shared host and assembled libraries. We added the revised brief after observing search misses. These exploratory runs establish neither local-model performance nor registry certification.

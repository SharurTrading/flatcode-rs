# Did runnable examples prevent repairs?

**Three of four submissions passed every check on the first build with the final examples.** The [original handoff](https://github.com/SharurTrading/flatcode-rs/tree/2da7dad05edc8a88904d1fdf5328cc4dfe3f36d6) passed once, plain Rust zero times. All 20 submissions passed by the five-build cutoff.

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) each built a ranked dispatch queue and a shared booking calendar. Each run started fresh with the same brief and caller types. For handoffs, a script assembled the first recommended component and wired it into an empty project. Both agents used the supplied libraries in every assisted submission.

## What passed without repairs?

| Workflow | First build behavior | First build all checks | Accepted by cutoff | Faults caught by caller tests |
| --- | ---: | ---: | ---: | ---: |
| Plain Rust | 3/4 | 0/4 | 4/4 | 24/24 |
| Original handoff | 4/4 | 1/4 | 4/4 | 24/24 |
| With examples | 4/4 | 3/4 | 4/4 | 24/24 |
| Direct predicate | 4/4 | 3/4 | 4/4 | 23/24 |
| Final examples | 4/4 | 3/4 | 4/4 | 24/24 |

Behavior requires ten hidden checks. All checks also require the caller’s tests, formatting and strict Clippy. All 16 libraries passed their tests and replay. We kept every attempt and charged every retry.

The examples showed [how to rank mixed directions](../catalog/rust/data/records/resolution/latest_ranked_slice.rs) and [how to write range fixtures](../catalog/rust/data/intervals/calendars/shared_slots.rs). After Clippy flagged a redundant closure, we showed how to pass a predicate directly. Only Dispatch changed for that round. We repeated Calendar unchanged.

We injected six faults per submitted caller. Independent checks caught all 120. One Luna test suite missed a caller that ignored the second calendar. We changed the example so each calendar affects the answer and checked that the fault failed the doctest. Both final examples assert on Rust’s `Result` and ran in the assembled library.

Luna’s final Dispatch implementation passed the hidden checks immediately. It needed one repair to the order expected by its own test. Luna also reran Calendar after adding coverage to an already passing submission.

## What did accepted work cost?

Each row covers two accepted tasks. Input columns are disjoint. Output includes reasoning once.

| Model and workflow | Uncached input | Cached input | Output | Est. USD | Est. USD per task |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna · Plain Rust | 14,264 | 163,473 | 10,075 | $0.008099 | $0.004049 |
| Luna · Original handoff | 19,183 | 314,188 | 11,925 | $0.011023 | $0.005511 |
| Luna · With examples | 11,647 | 119,470 | 8,047 | $0.006383 | $0.003191 |
| Luna · Direct predicate | 12,526 | 158,151 | 8,896 | $0.007282 | $0.003641 |
| Luna · Final examples | 12,087 | 139,728 | 8,224 | $0.006718 | $0.003359 |
| Terra · Plain Rust | 7,710 | 140,698 | 2,460 | $0.027045 | $0.013522 |
| Terra · Original handoff | 6,337 | 121,336 | 2,014 | $0.022474 | $0.011237 |
| Terra · With examples | 5,130 | 101,814 | 2,001 | $0.020226 | $0.010113 |
| Terra · Direct predicate | 5,106 | 101,842 | 1,955 | $0.019973 | $0.009987 |
| Terra · Final examples | 5,209 | 101,890 | 2,007 | $0.020338 | $0.010169 |

Counts come from agent usage counters. [OpenAI Standard API rates](https://developers.openai.com/api/docs/pricing) per million uncached input, cached input and output tokens were $0.10, $0.01 and $0.50 for Luna and $1, $0.05 and $5 for Terra. All requests used short context with zero cache writes. Estimated charges exclude local setup, grading and review.

These two tasks informed the examples. We ran each condition once per model and task. The results are exploratory and do not establish performance on unseen tasks or local models.

## What code did Terra write?

After validating and clipping busy intervals, Terra’s plain Calendar caller still needed this loop.

```rust
    occupied.sort_unstable_by_key(|interval| (interval.start, interval.end));
    let mut gaps = Vec::new();
    let mut cursor = window.start;
    for interval in occupied {
        if interval.start > cursor && interval.start - cursor >= minimum.get() {
            gaps.push(cursor..interval.start);
        }
        cursor = cursor.max(interval.end);
    }
    if window.end - cursor >= minimum.get() {
        gaps.push(cursor..window.end);
    }
    Ok(gaps)
```

With the revised handoff, [shared slots](../catalog/rust/data/intervals/calendars/shared_slots.rs) handled the scheduling. Terra’s entire function body mapped errors to the clinic’s own types.

```rust
    shared_slots(calendars, window, duration).map_err(|error| match error {
        CalendarError::ReversedWindow => ScheduleError::ReversedWindow,
        CalendarError::ReversedBusy(at) => ScheduleError::ReversedBusy {
            calendar_index: at.calendar_index,
            interval_index: at.interval_index,
        },
    })
```

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

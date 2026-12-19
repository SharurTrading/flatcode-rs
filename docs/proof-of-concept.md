# Does Flatcode deliver correct code with fewer retries?

**All four full handoff submissions passed by the cutoff. Three of four plain Rust submissions passed.** On the first build, plain Rust passed every check twice and the full handoff once. With two tasks per model we see reuse, but no consistent reduction in retries.

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) each built a ranked dispatch queue and a shared booking calendar. Each run started fresh with the same brief and caller types. First we compared plain Rust with letting the agent assemble the top match. Then we tried two handoffs. A script assembled that match in an empty project and wired the dependency before the agent started. The agent could decline it.

## What passed on the first build?

| Workflow | Behavior | All checks | Accepted by cutoff | Faults caught by caller tests |
| --- | ---: | ---: | ---: | ---: |
| Plain Rust | 3/4 | 2/4 | 3/4 | 18/18 |
| Agent assembles | 4/4 | 1/4 | 4/4 | 24/24 |
| Short handoff | 2/4 | 0/4 | 4/4 | 22/24 |
| Full handoff | 2/4 | 1/4 | 4/4 | 24/24 |

Behavior requires ten independent checks on the first saved build. All checks also require formatting, strict Clippy and caller tests. All 12 supplied libraries passed tests and replay. We scored at submission or the fifth non-format build, whichever came first. Luna took eight builds on plain Calendar and six when assembling. Its plain caller missed the first free interval, `0..5`. We charged every attempt.

We injected six faults per accepted caller. The independent checks caught all 90. The short handoff omitted the ranking direction and both agents initially inverted it. The full handoff added the component’s purpose, including “rank descending”. Terra got the order right immediately. Luna needed repairs. Both search results and the assembled sources stayed identical as the catalog grew from 508 to 535 modules.

## What did accepted work cost?

| Model and workflow | Uncached input | Cached input | Output | Accepted | Est. USD | Est. USD per acceptance |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna, plain | 18,156 | 376,147 | 12,779 | 1/2 | $0.011967 | $0.011967 |
| Luna, agent assembles | 27,743 | 405,705 | 18,245 | 2/2 | $0.015954 | $0.007977 |
| Luna, short handoff | 15,858 | 163,484 | 10,841 | 2/2 | $0.008641 | $0.004321 |
| Luna, full handoff | 20,992 | 189,244 | 14,673 | 2/2 | $0.011328 | $0.005664 |
| Terra, plain | 6,675 | 121,538 | 2,293 | 2/2 | $0.024217 | $0.012108 |
| Terra, agent assembles | 8,930 | 251,673 | 2,813 | 2/2 | $0.035579 | $0.017789 |
| Terra, short handoff | 7,026 | 140,336 | 2,379 | 2/2 | $0.025938 | $0.012969 |
| Terra, full handoff | 6,496 | 121,424 | 2,076 | 2/2 | $0.022947 | $0.011474 |

The token counts come from each agent’s final usage counters. Output includes reasoning once. We divided all spending, including failures, by accepted tasks. [OpenAI Standard API rates](https://developers.openai.com/api/docs/pricing) per million uncached input, cached input and output tokens were $0.10, $0.01 and $0.50 for Luna and $1, $0.05 and $5 for Terra. All requests used short context with zero cache writes. Estimates exclude setup, grading, catalog development and review. We measured hosted coding agents only.

**Correction.** The [earlier comparison](https://github.com/SharurTrading/flatcode-rs/tree/c1c6ddd04555b98586866f43cb0075af1e09b554) used edit and CLI counts to estimate savings. We withdraw that estimate. With all agent tokens counted, searching from stdin cost Luna $0.02107 versus $0.01074 plain and Terra $0.03098 versus $0.02269 plain.

## What code did the caller keep?

After validating and clipping busy times, Terra’s plain Calendar caller still needed this loop.

```rust
    busy.sort_unstable_by_key(|interval| (interval.start, interval.end));
    let mut gaps = Vec::new();
    let mut cursor = window.start;
    for interval in busy {
        if interval.start > cursor && interval.start - cursor >= minimum_duration.get() {
            gaps.push(cursor..interval.start);
        }
        cursor = cursor.max(interval.end);
    }
    if window.end - cursor >= minimum_duration.get() {
        gaps.push(cursor..window.end);
    }
    Ok(gaps)
```

With the full handoff, [shared slots](../catalog/rust/data/intervals/calendars/shared_slots.rs) handled the scheduling. Terra’s entire function body translated errors into clinic terminology.

```rust
    shared_slots(calendars, window, duration).map_err(|error| match error {
        CalendarError::ReversedWindow => ScheduleError::ReversedWindow,
        CalendarError::ReversedBusy(interval) => ScheduleError::ReversedBusy {
            calendar_index: interval.calendar_index,
            interval_index: interval.interval_index,
        },
    })
```

Luna duplicated validation after an import failed. We then re-exported the interval error type. Its unchanged first draft passed all ten behavior checks with that fix, but still failed Clippy. The recorded scores use the original library.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

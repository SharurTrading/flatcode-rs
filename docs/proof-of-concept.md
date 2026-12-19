# What did Flatcode save?

**Luna and Terra wrote 48% fewer implementation tokens and 25% fewer tokens including caller tests** across two Rust features. All 12 submissions passed formatting, strict Clippy, their own tests and ten hidden checks each. All eight assembled libraries passed their tests and replayed.

Dispatch selects the latest update for each job, filters it and returns a ranked page. Calendar finds shared booking windows and identifies invalid intervals. We froze the [506-module catalog](https://github.com/SharurTrading/flatcode-rs/tree/48bbc2a3a744f91976a8e82217eef3c28d2c416a/catalog/rust) and ran each model three ways. The previous CLI asked agents to describe the operation. With the new CLI, agents reused the original brief, checked the match and ran the suggested command.

```sh
flatcode --find - < brief.md
flatcode assemble data.shared_slots@0.1.0
```

## How much code did each model write?

Each cell shows **implementation / total caller source** tokens across both tasks. Totals include the agent’s tests. We excluded the supplied host and the libraries Flatcode assembled.

| Hosted model | Plain Rust | Previous CLI | Original brief |
| --- | ---: | ---: | ---: |
| Luna, max | 777 / 2,487 | 358 / 1,738 | 354 / 1,722 |
| Terra, medium | 562 / 1,542 | 395 / 1,405 | 341 / 1,290 |

Both models found the full component on their first search for both tasks. Across those four runs, CLI calls fell from 12 to 8, command tokens from 636 to 92 and reply tokens from 1,520 to 752. Failed builds fell from four to two. On [87 saved searches](../tests/fixtures/discovery.tsv), the top match stayed correct 83 times and the top three included the target every time. Single-query replies shrank 20%.

**Estimated cost fell 29–30% for Luna and 10–12% for Terra versus plain Rust.** We counted source and manifest additions at each build and at submission, plus CLI commands and replies. We priced output at 5–10 times input. The combined estimate fell 25–26% versus the previous CLI. This proxy omits reasoning, file reads, other tool traffic and edits between builds. We had no billing data.

## What did the callers keep?

Terra’s plain Calendar implementation validated and clipped busy intervals, then found gaps with this loop.

```rust
    busy.sort_unstable_by_key(|interval| interval.start);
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

With [shared slots](../catalog/rust/data/intervals/calendars/shared_slots.rs), Terra’s entire function body maps errors into the clinic’s own types. The clinic supplies the calendars, hours and minimum duration.

```rust
    shared_slots(calendars, window, duration).map_err(|error| match error {
        CalendarError::ReversedWindow => ScheduleError::ReversedWindow,
        CalendarError::ReversedBusy(position) => ScheduleError::ReversedBusy {
            calendar_index: position.calendar_index,
            interval_index: position.interval_index,
        },
    })
```

## Did the tests catch mistakes?

We introduced six faults per task, one at a time, in disposable copies of the callers. Independent checks caught all 72. The agents’ own tests caught 23/24 with plain Rust, 24/24 with the previous CLI and 22/24 with the original brief. In the last group, Terra’s Calendar tests missed reversed results and the loss of gaps exactly as long as the requested booking. Independent integration tests still matter.

We ran each condition once per task with hosted `gpt-6-luna` and `gpt-6.1-terra`, identical caller types and up to five non-format builds. Counts use `o200k_base`. The CLI and its instructions changed together. These exploratory results do not establish local-model performance, general code quality or registry certification.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

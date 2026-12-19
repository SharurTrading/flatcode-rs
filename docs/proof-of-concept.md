# Can a small model ask for a snippet and use it?

```sh
flatcode add "booking availability"
```

This request installs a checked [capacity calendar](../catalog/rust/data/intervals/calendars/capacity_calendar.rs) and connects it to the Rust package. The agent gets the import and a short contract. It owns the equipment names, validation order and decisions about which bookings to offer.

**Across four pairs of Festival runs, agents with a prepared library used 27.8% fewer output tokens and passed 4/4 submissions, against 3/4 with plain Rust.** We tested the one-command setup separately.

## What did the coding agents spend?

Festival asks for an equipment reservation report. Bookings use different quantities, some overlap and some fall outside the requested window. Agents must detect overloads, report peak use and suggest feasible times.

| Two runs per row | Accepted | First clean | Caller lines | Uncached input | Cached input | Output | Est. USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 2/2 | 0/2 | 604 | 64,570 | 438,797 | 33,043 | $0.027366 |
| Luna · prepared | 2/2 | 0/2 | 269 | 38,570 | 268,590 | 23,842 | $0.018464 |
| Terra · plain Rust | 1/2 | 1/2 | 350 | 15,990 | 92,660 | 4,763 | $0.044438 |
| Terra · prepared | 2/2 | 2/2 | 205 | 24,851 | 66,668 | 3,437 | $0.045369 |

The assisted projects included `weighted_occupancy` and `grid_availability` before the agents started. All four assisted callers used both. Across models, estimated spend fell 11.1%. Cost per accepted submission fell from $0.023935 to $0.015958, including the failed run. Terra spent 2.1% more in total with Flatcode. Its additional uncached input outweighed the output savings.

All four assisted and three plain callers passed the independent tests on their first build. Luna needed repairs for lint or caller tests in every run. A plain Terra caller passed its own tests but counted reservations ending at the window start toward the peak. It failed three independent tests. We introduced six faults per accepted submission. Caller tests caught 22/24 with Flatcode and 13/18 with plain Rust. The independent tests caught all 42.

## What happens when agents run the command?

We gave each model the command above in a fresh package, once with the original response and once after adding explicit error variants and result fields. All four used `CapacityCalendar` and read some installed source. Three passed every check on their first build, including both runs with the revised response. One needed a repair.

| Setup included | Accepted | Uncached input | Cached input | Output | Est. USD |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna | 2/2 | 49,831 | 416,951 | 27,478 | $0.022892 |
| Terra | 2/2 | 20,610 | 185,740 | 3,807 | $0.048932 |

With setup, agents used 31,285 output tokens against 37,806 in the plain runs. **Estimated spend was essentially level** ($0.071824 vs $0.071804). These four extra runs tested integration with a supplied phrase. Independent discovery and consistent end-to-end savings remain unproven.

## What code changed?

In an accepted plain Rust submission, Terra built a map of releases and acquisitions. This loop checked for overloads.

```rust
let mut occupied = 0u128;
for (at, (released, acquired)) in events {
    occupied -= released;
    occupied += acquired;
    if occupied > u128::from(resource.capacity) {
        return Err(OverCapacity {
            resource_index: i,
            at,
        });
    }
}
```

With the command, Terra passed each pool to the calendar. The same operation checked the timeline, found the peak and retained the availability constraints.

```rust
let peak = calendar
    .include(resource.capacity, demands[resource_index], bookings)
    .map_err(|error| match error {
        CapacityError::Exceeded(at) => ReportError::OverCapacity { resource_index, at },
        _ => unreachable!("window and bookings were validated"),
    })?;
```

## What does this establish?

These are small development experiments on a known task. The [earlier Shipyard trial](https://github.com/SharurTrading/flatcode-rs/blob/5e9da56278aaf872f20d5281326c1da94a29bca2/docs/proof-of-concept.md) also found savings after combining related operations. Results can change with the workload, model and cache.

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) used fresh sandboxed projects outside Flatcode. The paired runs reversed launch order. Plain projects had no dependencies. Agents could run up to three builds. Acceptance required formatting, caller tests, strict Clippy, 20 independently authored hidden tests and, where applicable, library tests and replay. We separately checked the weighted sweep against tick-by-tick counts in 28,224 small cases.

Lines exclude dependencies, blanks, comments and tests. Final usage includes repairs and counts reasoning once in output. [Standard API estimates](https://developers.openai.com/api/docs/pricing) use $0.10, $0.01 and $0.50 per million uncached input, cached input and output tokens for Luna and $1, $0.05 and $5 for Terra. Prices exclude study design, grading and review. Cache state varied.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

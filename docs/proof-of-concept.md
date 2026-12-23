# Would the tests catch a broken box office?

**The same local AI built two ticketing libraries, then changed each one. Both passed 35 of 36 independent checks.** The clearest difference showed up when we deliberately broke search. The tests supplied by Flatcode caught six of eight bugs. The tests Muse wrote from scratch caught one.

## Same brief, two empty directories

An oversold theatre needs to decide who gets in, who waits and how much to refund. We gave Muse the same rules and Rust interfaces twice. It could fix its work using compiler messages and its own tests. We kept the independent checks hidden.

```mermaid
flowchart TD
    A[Same theatre brief] --> B[Empty Rust library]
    A --> C[Architect blueprint]
    C --> D[Flatcode generates records, services and tests]
    B --> E[Muse builds the whole library]
    D --> F[Muse adds the theatre rules]
    E --> G[Muse changes its own library]
    F --> H[Muse changes its own library]
    G --> I[Same independent checks]
    H --> I
```

Then we surprised both with a sponsor policy. A sponsor group can split if at least half its members get seats. The door and refunds must agree.

```mermaid
flowchart LR
    A[5 sponsor tickets] --> B{Seats left?}
    B -->|3| C[Admit 3 and refund 2]
    B -->|2| D[Waitlist all 5 and refund 5]
```

Both handled all nine new cases on the first try. Both missed the same original check. The brief said to include zero totals. The check expected an empty report when nobody qualified for a refund. We kept the miss in the score.

## What would survive a bad edit?

We introduced one mistake at a time in copies of each finished project and ran the tests a developer would inherit.

| Bugs caught by the project's tests | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Missing results, chosen before the trial | 6/6 | 6/6 |
| Seating and refund mistakes, chosen afterwards | 6/8 | 8/8 |
| Search mistakes, chosen afterwards | 1/8 | 6/8 |

**A test named “rounds up” can still miss a rounding bug.** Muse alone checked 90% of 30 cents. Either rounding direction gives 27. With Flatcode, Muse checked 101 cents and expected 91. Rounding down gives 90 and fails the test. Muse wrote both business tests. Flatcode supplied the search tests, which still missed double-counting repeated words and ranking repetition above distinct matches.

## How easy was the code to maintain?

Muse alone expressed the sponsor threshold clearly with `seats.div_ceil(2)`, but repeated the logic for finding the latest booking. Flatcode shared that logic across services. Muse still ran it twice for refunds and copied whole bookings unnecessarily.

| One local trial | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Build repairs | 1 | 4 |
| Coder input tokens including reuse | 17,859 | 48,148 |
| Coder output tokens including repairs | 13,072 | 13,122 |
| Prepare 10,000 bookings and run 40 searches | 61.8 ms | 10.1 ms |
| Calculate refunds | 4.3 ms | 8.0 ms |

Flatcode's Rust search indexed words once. Muse alone scanned every booking on every query. Muse alone was faster at seating, door lists and refunds. **The assisted project had stronger regression tests, with no overall saving in coder output.** One paired trial cannot establish a general advantage.

## The two local models

On a 32 GB M2 Max, stock `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` wrote code. A classifier on `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` learned from 1,304 navigation requests without snippet code. It chose the project map in both assisted sessions. The architect supplied a separate 297-token blueprint.

### What SQLite changed

The [project index](design/architecture-model.md#navigate-a-generated-project) helps agents find code without repeated `grep` searches. Its optional SQLite cache reuses unchanged file information and checks the source on each lookup. In an [earlier timing test](design/evaluation.md#local-repair-trial), an exact snippet lookup took 10.3 ms with the cache and 16.6 ms without. The theatre library runs independently and uses no SQLite.

## What to test next

Muse rewrote whole files to fix small type errors. We’ve since added a [function editor](design/architecture-model.md#navigate-a-generated-project) and tests for the two missed search bugs. The regenerated scaffold caught **8/8** on a replay of those same search faults. Can Muse now finish with fewer repairs? The next comparison needs a fresh project and fault cases chosen in advance.

[Trial design and measurements](design/evaluation.md#box-office-build-and-maintenance) · [Earlier navigation trials](design/evaluation.md#warehouse-change)

# Can a local AI build a courier service with less code to write?

**Muse used 59% fewer output tokens with Flatcode. Both Rust libraries passed all 22 independent checks.** Most of the saving came from building the first version. The project built from scratch caught more of our planted business bugs.

## One brief, two projects

A courier needs to find parcels and credit customers for late deliveries. A parcel can have several updates. If the latest updates disagree, the courier must flag the parcel and hold the credit.

```mermaid
flowchart TD
    A[Same courier brief] --> B[Empty Rust library]
    A --> C[147-token architect blueprint]
    C --> D[Flatcode generates records, search and conflict checks]
    B --> E[Muse writes the whole library]
    D --> F[Muse adds the credit rules]
    E --> G[Change its own project]
    F --> H[Change its own project]
    G --> I[Same hidden tests]
    H --> I
```

Then we changed the rules for air deliveries. Both versions passed all seven new cases on their first attempt. The assisted version needed one cleanup for duplicate branches.

```mermaid
flowchart LR
    A[Air parcel delayed] --> B{How long?}
    B -->|Under 10 minutes| C[No credit]
    B -->|10 to 59 minutes| D[15% up to 750 cents]
    B -->|60 minutes or more| E[35% up to 1500 cents]
```

## What changed?

| One paired trial, including repairs | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Build output tokens | 8,480 | 2,139 |
| Maintenance output tokens | 2,693 | 2,411 |
| Total coder output | 11,173 | 4,550 |
| Total coder input, including reuse | 19,766 | 27,927 |
| Build repairs + maintenance repairs | 3 + 0 | 1 + 1 |
| Model and tool time | 12m 58s | 7m 53s |
| Business faults caught by project tests | 8/8 | 6/8 |

**The biggest gain came from reuse.** Muse alone had to fix reference errors and a search that returned every parcel for punctuation. Flatcode supplied those pieces. Its search indexed words once. Preparing 10,000 current parcels and running 40 searches took 8 ms versus 91 ms. Muse alone calculated credits faster, 2.1 ms versus 3.4 ms.

**The ordinary project had clearer credit calculations.** Its tests also caught two specific mistakes the assisted tests missed, involving lowercase route names at 60 minutes and the cap on a 10,000-cent fee. Both suites caught broader versions of those mistakes.

**What we fixed after the trial.** We had asked Muse to edit a file Flatcode manages, which blocked the next update. The blueprint now registers the credit module. In a fresh replay we added another module, kept the original credit code and passed all 22 checks.

Two reviewer-written tests also brought the assisted project to **8/8 on the known faults**. The table keeps Muse’s original score. We haven’t yet tested whether the new guidance helps Muse catch those mistakes independently.

## The two local models

On a 32 GB M2 Max, stock `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` wrote the Rust. A classifier on `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` learned from 1,304 tool requests without snippet code.

### What SQLite changed

The [project index](design/architecture-model.md#navigate-a-generated-project) helps agents find code without repeated `grep` searches. SQLite caches unchanged source information. The courier library runs independently. This trial measured the whole workflow. It cannot isolate the effect of SQLite, the editor or the navigator.

[Method and measurements](design/evaluation.md#courier-build-and-maintenance) · [Earlier box office trial with almost identical output totals](design/evaluation.md#box-office-build-and-maintenance)

# Can a local AI build and maintain a tool rental service?

**Both libraries passed all 20 independent checks. Both caught nine of ten planted pricing bugs.** Flatcode needed one fewer repair, but Muse wrote 35% more output and took longer. This single run showed no advantage in the final scores.

## One brief, two projects

A rental shop needs to find equipment and calculate bills. If two updates disagree about a rental, the shop must flag it and hold the charge. Then we added a club discount with different free hours, prices and caps. Muse changed each project separately.

```mermaid
flowchart TD
    A[Same rental brief] --> B[Empty Rust library]
    A --> C[151-token blueprint]
    B --> D[Muse writes everything]
    C --> E[Flatcode supplies records, search and reconciliation]
    E --> F[Muse writes billing and tests]
    D --> G[Add club pricing]
    F --> H[Add club pricing]
    G --> I[Same independent checks and planted faults]
    H --> I
```

## What changed?

| One paired trial including repairs | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| First build, independent checks | Did not compile | 15/15 |
| After the price change | 20/20 | 20/20 |
| Planted faults caught before → after | 5/5 → 9/10 | 5/5 → 9/10 |
| Build repairs + maintenance repairs | 2 + 0 | 1 + 0 |
| Build output tokens | 4,983 | 5,979 |
| Maintenance output tokens | 2,461 | 4,068 |
| Total coder output | 7,444 | 10,047 |
| Total coder input including reuse | 15,598 | 36,736 |
| Model and tool time | 5m 07s | 8m 22s |

The independent checks ask whether the shop gets the right answer. The planted faults ask a different question. If someone breaks a pricing rule later, will the project's own tests warn them? Both missed a bug that gave a lowercase `club:` branch the wrong price at 31 hours.

**Where reuse helped.** The plain library assembled groups of rentals and compared several layers of references to catch conflicts. The assisted library called `services::agreed(rows)`. It also indexed search terms once. The plain version split every rental into words again on each search.

**Where time went.** Flatcode's first submission passed the independent build checks but three of its own tests expected incorrect prices. The repair included four more lookups and two complete files. The plain version initially failed to compile.

**What changed afterward.** The assisted coder copied 140 unchanged test lines. The editor can now accept just the new tests. Replaying the saved answer took 1,734 tokens instead of 3,561 and produced identical files after formatting. This replay measures the size of the edit. It leaves the original model scores unchanged.

## The two local models

On a 32 GB M2 Max, Muse Glimmer 1.5 30B wrote the code. A classifier trained on 1,304 tool requests using `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` suggested a lookup for the assisted build.

**Faster generation.** On two short Rust prompts, Muse generated 16.8 tokens per second with drafting off, 28.6 with three draft tokens and 41.8 with seven. All three settings produced identical Rust on those prompts. Both rental projects used seven. Reading files and repairing mistakes still took time.

### What SQLite changed

The [project index](design/architecture-model.md#navigate-a-generated-project) uses SQLite to cache source information across lookups. It helps agents find code without repeated `grep` calls. The generated library runs on its own. This comparison measures the entire workflow and cannot isolate the effect of the index.

[Method and measurements](design/evaluation.md#rental-build-and-maintenance) · [Earlier courier trial](design/evaluation.md#courier-build-and-maintenance)

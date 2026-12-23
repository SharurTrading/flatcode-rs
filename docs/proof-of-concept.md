# Can a local AI build a business app and keep it working?

We asked Muse to build the Rust library behind a stage production company twice. It had to search jobs, schedule work in order, calculate balances and assign crews. Then the company introduced cheaper matinees and travelling crews. Each version had to adapt its own code and keep the old tests passing.

**Both worked. The biggest difference was how the code handled more work.** The scheduler Flatcode supplied was much faster on long chains of jobs. Muse wrote better payment handling on its own.

```mermaid
flowchart TD
    A[Same business rules] --> B[Empty Rust library]
    A --> C[Blueprint for four workflows]
    C --> D[Flatcode generates tested Rust]
    B --> E[Muse builds the whole library]
    D --> F[Muse connects the business rules]
    E --> G[Change prices and crew rules in this library]
    F --> H[Change prices and crew rules in this library]
    G --> I[Independent checks, planted bugs and timing]
    H --> I
```

| One paired trial | Muse alone | Muse with Flatcode |
| --- | ---: | ---: |
| Independent checks before → after changes | 13/13 → 15/15 | 13/13 → 15/15 |
| Planted bugs caught by each project's tests | 9/9 → 15/15 | 9/9 → 15/15 |
| Schedule 2,048 jobs in a chain | 271.46 ms | **2.30 ms** |
| Bill 2,048 independent jobs | **2.09 ms** | 7.94 ms |
| Coder output including repairs | 37,007 tokens | 37,932 tokens |
| Local model time | 24m 52s | 25m 08s |

**Why the difference?** Imagine each job must wait for the previous one. Plain Muse traced the chain again from every job. Flatcode’s scheduler could advance through the chain in order. In billing, plain Muse grouped payments once. The assisted coder searched every payment again for each job.

**Where the savings went.** For the core services, Flatcode cut coder output from 14,094 to 2,656 tokens. Connecting those services and repairing tests used up the savings. Four repairs rewrote a whole test file for one case. We replayed just the changed test bodies and got identical files after formatting.

## What improved after the trial?

We added two reusable Rust components and wired them into a copy of the assisted project by hand. With 2,048 jobs, [grouping payments once](../catalog/rust/data/collections/grouping/saturating_totals.rs) cut billing from **7.55 to 2.68 ms**. [Reserving crews by capacity](../catalog/rust/data/optimization/allocation/best_fit_pool.rs) cut assignment from **86.30 to 2.10 ms** when every crew qualified. When nobody qualified, the new version still spent 20.62 ms checking candidates.

The updated copy passed the same checks and caught all 15 faults. These [fresh timings](design/evaluation.md#stageworks-replay) measure the code changes. We haven’t tested whether Muse would choose the components unaided.

## The two local models

Muse Glimmer 1.5 30B wrote both libraries on a 32 GB M2 Max. Our smaller navigation model, `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit`, can suggest tools for ambiguous requests. This trial supplied known targets directly and ran Muse alone in both paths.

### What SQLite changed

The [project index](design/architecture-model.md#navigate-a-generated-project) caches source locations in SQLite. The editor can retrieve a function and its test outline together, saving repeated searches with `grep`. We measured the whole workflow here. The timing rows measure the resulting Rust libraries, which work independently of Flatcode.

**What we’ll try next.** Give Muse a different business with similar problems and see whether it uses the components and fixes individual tests without rewriting files. One supervised pair and faults in two functions can’t establish a general advantage.

[Stageworks method and data](design/evaluation.md#stageworks-build-and-maintenance) · [Earlier rental trial](design/evaluation.md#rental-build-and-maintenance)

# What did Flatcode change for a print shop?

> Local Muse passed 142 of 142 checks with Flatcode and 136 without it. The difference came from one scheduling bug that survived a handoff.

Each model built a Rust app to search print jobs, schedule work around missing parts and cycles, and calculate prices. A fresh session added pickup search and volume pricing without grader feedback. Both sides received the architect’s plan and acceptance criteria. The assisted side also generated Rust from a prepared blueprint.

## At a glance

Each cell compares **plain Rust → Flatcode** across the build and change. The last column measures how many injected business faults the maintained project’s own tests caught.

| Model | Functional checks | Long chains | Elapsed time | Output tokens | Business faults |
| --- | ---: | ---: | ---: | ---: | ---: |
| Muse Glimmer 1.5 30B, local | 134 → 140 of 140 | 2 → 2 of 2 | 37m 47s → 32m 35s | 27,725 → 20,068 | 10 → 9 of 10 |
| Luna high | 140 → 140 of 140 | 0 → 2 of 2 | 3m 10s → 2m 17s | 8,707 → 5,363 | 7 → 8 of 10 |
| Sol medium | 140 → 140 of 140 | 2 → 2 of 2 | 4m 46s → 3m 25s | 13,173 → 8,412 | 10 → 10 of 10 |

Plain Luna exceeded the 120-second application test limit on a 12,000-job dependency chain at each stage. Sol passed every scored case either way. All projects passed formatting, strict Clippy and their own tests. Every assisted project regenerated its managed files unchanged.

## The scheduler bug

Job 1 needs jobs 2 and 3. Job 2 also needs job 3. Job 3 needs missing job 4. The only blocker is **4**. Plain Muse reported **2, 3 and 4**. It marked siblings visited as soon as it queued them, so its cycle detector could finish job 2 before exploring job 3.

```rust
// Plain Muse, inside the dependency traversal
if visited.insert(*dep) {
    stack.push((*dep, false));
}
```

All 22 of plain Muse’s final tests passed. Independent checks caught the same three bad graphs at both stages. The four-job example above is a separate reproduction, excluded from the score.

```rust
// Assisted Muse, calling the generated workflow
let production = pressroom::workflows::plan_production(&job_source);
```

Assisted Muse handled the graphs correctly and wrote 629 lines of application Rust including tests, down from 918. The generated files add more code to maintain. Muse also duplicated the generated record types and silently returned an empty schedule on planner errors. Luna reused the types directly with `pub use pressroom::domain::{Job, Quote};`.

## What the architect added

Assisted Muse’s tests missed a fault that discarded declined quotes before selecting the newest revision. The architect’s checks caught it. Together, project and architect tests caught all ten selected business faults in every maintained app. All approaches also passed 13 architect checks, two ordering checks and detected all 18 injected report faults. These cases cover only the behaviors tested.

## Scope and cost

We ran one pair per model on Flatcode `759b3a2`, before the catalog expansion. The 140 functional cases comprise 67 build checks and 73 change checks. Timings include tool use and retries and exclude architecture design and grading. Local Muse ran serially in Unsloth with UD-Q4_K_XL quantization and no generation deadline. The hosted runs stayed within their original 15-minute session limits. Hardware and caching differ across models. We ran no formal proofs or application benchmarks.

[Per-stage data](pressroom.csv) includes reported input, cache hits and output, counting reasoning once within output. Blank fields indicate unavailable or inapplicable measurements. At the rates recorded for this trial, extra input outweighed output savings. Estimated API charges rose from $0.01172 to $0.01254 for Luna and $0.22961 to $0.28613 for Sol. Local usage has no API charge. [Earlier trials](https://github.com/SharurTrading/flatcode-rs/blob/463f6f9c9eb3632a34f29b135af136c4b34aef8b/docs/proof-of-concept.md) used a different handoff.

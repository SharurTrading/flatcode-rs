# Can Flatcode get a print shop running faster?

**Sol finished the build and the change 84.5 seconds sooner with Flatcode.** Both projects passed every independent check and scored 9/10 in code review. Flatcode cut output tokens by 40%. Reading more input raised estimated API cost by 15%. This run showed a speed benefit. It left the case for better overall code quality open.

## One build, one handoff

Two GPT-6.2 Sol agents at medium effort started in separate empty projects. Each built a Rust app to search print jobs, schedule work around missing parts and cycles, reconcile quotes and calculate costs. Only one had Flatcode. A fresh Sol medium maintainer took over each project without grader feedback and added pickup search and volume pricing.

| Measure | Plain Rust | Rust with Flatcode |
| --- | ---: | ---: |
| Independent checks, build + change | 68/68 + 74/74 | 68/68 + 74/74 |
| Injected report faults caught | 18/18 | 18/18 |
| Additional business faults caught after the change | 10/10 | 10/10 |
| Build | 190.05 s | 139.61 s |
| Change | 118.53 s | 84.47 s |
| Fresh input tokens | 37,782 | 71,547 |
| Cached input tokens | 337,730 | 599,945 |
| Output tokens | 13,889 | 8,348 |
| Estimated API cost | $0.24823 | $0.28657 |

The independent totals include a 12,000-job dependency chain at each stage. Both projects passed formatting, strict Clippy and their own tests. We injected faults one at a time to see whether each project's tests would catch them. Examples included accepting a stale quote and ignoring the requested pickup page. Both Flatcode blueprints reproduced every managed file byte for byte. We did not run benchmarks or formal proofs on the apps.

## What changed in the code

The plain Rust maintainer wanted a shared eligibility rule. The same condition appeared in two places.

```rust
// production.rs
.filter(|job| job.approved && job.copies > 0)

// search.rs
Scope::Pickup => job.approved && job.copies > 0,
```

The Flatcode maintainer added pickup to the workflow outputs and reused the production rule in one new step. Both searches read the same current jobs. The agent wrote the pricing change in Rust.

```toml
steps.pickup_jobs = { pattern = "search", from = "current_jobs", text = ["title"], policy = "ready_for_print" }
```

A separate Sol medium reviewer saw both stages with method labels hidden, though generated code was recognizable. Both earned full marks for vocabulary, behavior tests and change locality. Plain Rust lost a point for duplicating the rule. Flatcode lost a point for separation and unnecessary code. Its workflow built an unused quote map even though consensus already selects the latest revision.

The maintained Flatcode app had 556 handwritten Rust lines and 44 blueprint lines, plus 1,953 generated Rust lines. Plain Rust had 945 lines. Counts include tests, comments and blanks. The assisted agents asked for clearer guidance on consensus and a generated test that selects the latest revision before filtering for eligibility.

## Limits and cost

We ran one pair per stage on Flatcode `4729760`. Each stage ran concurrently in isolated directories with offline tools and a 15-minute limit. Times include local retries and feedback. The assisted author chose explicit workflow steps. This comparison leaves feature shorthand and validation reuse unmeasured. The [earlier Luna and Astra comparison](https://github.com/SharurTrading/flatcode-rs/blob/d493a7ca19b086ea3da880e9f962a937173227df/docs/proof-of-concept.md) used an older compiler.

[Per-stage data](pressroom.csv) counts reasoning once within output. We used [OpenAI's GPT-6.2 Sol rates](https://developers.openai.com/api/docs/models/gpt-6.2-sol?site_locale=en) of $2 per million fresh input tokens, $0.10 cached and $10 output. The extra input cost about 9.4 cents and the output savings covered 5.5 cents. Estimates exclude development, setup, grading, review and local compute.

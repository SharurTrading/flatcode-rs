# Flatcode proof of concept with fine-tuned Gemma 4 E4B and Muse

> Fine-tuned Gemma 4 E4B selected the right command on **191 of 204 requests**. In a repair shop app, both stock Gemma sizes passed four independent business checks after two repair prompts each. Stock Muse passed them on its first build.

**Train the model to use the catalog.** Asking a small model to remember every implementation, version and edge case would tie its knowledge to a snapshot. Flatcode keeps those details in a versioned catalog. An architect describes the design in a blueprint, Flatcode resolves the dependencies, and the coding model works from the relevant interfaces.

```mermaid
flowchart LR
    A[Architect] --> B[Blueprint]
    B --> C[Flatcode]
    D[Versioned catalog] --> C
    E[Fine-tuned Gemma] -->|Tool request| C
    C -->|Assignment and API| F[Coding model]
    C -->|Rust and tests| G[Application]
    F -->|Business rules| G
    G --> H[Independent checks]
```

## At a glance

| Question | Result |
| --- | --- |
| Can a small model choose the right tool? | [Fine-tuned Gemma](#fine-tuned-gemma-4-e4b-for-tool-selection) scored 93.6% on the main set and 101/102 on a separate challenge. |
| Can it use new components? | [Five new components](#can-the-catalog-grow-without-retraining) worked by ID. Short descriptions alone failed on all five. |
| Who writes the application? | [Stock coding models](#repair-shop) implemented the rules. The fine-tuned adapter kept returning tool commands when asked for Rust. |
| Does Flatcode help compared with plain Rust? | In the [paired print shop trial](#print-shop-with-and-without-flatcode), Muse passed 142/142 checks with Flatcode and 136/142 without. |

## Fine-tuned Gemma 4 E4B for tool selection

**About 58 minutes on a Mac with an M2 Max and 32 GB of unified memory.** We ran the full V3 fine-tune locally in Unsloth Studio. The two earlier 113-step trials each took about nine minutes.

Setup was straightforward. We [generated the training and validation files](design/development-lifecycle.md#train-tool-selection), selected Gemma 4 E4B in 4-bit MLX format, loaded both files and ran QLoRA for one epoch. V3 covered 9,155 tool conversations in 1,145 steps. The training targets were commands, with no snippet implementations.

| Same 204 requests | Stock Gemma | First adapter | Second adapter | V3 |
| --- | ---: | ---: | ---: | ---: |
| Correct command from request alone | 0 | 101 | 115 | **191** |
| Correct command with a guide | 60 | 76 | 95 | **175** |
| Unrequested writes proposed without a guide | 0 | 12 | 8 | **0** |

A usable answer had to be one command. Equivalent arguments counted. Markdown and explanations failed the format check. We scored proposals offline. The [experimental worker](../tools/worker_trial.py) translates V3's shorter commands and requires independent approval for writes and Cargo. Training duration, examples, vocabulary and guides changed together.

**Wording mattered.** V3 got 158/168 targets absent from training and completed 17/20 error recovery scenarios. On 24 fresh print shop tasks it got 16 right with casual wording and 21 with explicit handoffs. Asked what would change in `app`, it omitted the destination. Naming the plan, destination and preview action together fixed that example.

## Can the catalog grow without retraining?

We kept V3 frozen and added five components after training. Their IDs were absent from both training and validation. We asked for each component twice and checked which file the first command actually returned on Flatcode `894572a`.

| What the architect supplied | Correct first export |
| --- | ---: |
| Exact ID, such as `backend.sync_bounded_queue` | **5/5** |
| Short description of the same behavior | **0/5** |

With the ID, Gemma proposed `flatcode get backend.sync_bounded_queue`. Flatcode returned the versioned Rust source and tests. With descriptions, two requests returned the wrong component, one needed clarification and the guard rejected two commands, including an unsolicited write. No files were written.

This small trial supports handing off known IDs. Finding the right component from a description remains an open problem. We have yet to measure how discovery changes as the catalog grows.

## Repair shop

A two-place bench receives jobs 8, 3 and 2. The demo admits 2 and 3 and defers 8. Flatcode generated the latest-revision lookup, search and [shared queue](../catalog/rust/backend/threads/coordination/sync_bounded_queue.rs). The architect supplied the blueprint, interfaces, demo and separate acceptance checks. Fine-tuned Gemma V3 handled four read-only lookups. Asked to write three Rust files itself, it returned three commands.

We gave the same lookup results to three stock models. Each tried three function bodies and, separately, three complete files with tests. We allowed 400 output tokens per body and 1,600 per file. All used Flatcode `894572a` on this one supervised task.

| Stock coding model | Function bodies | Complete files on first attempt |
| --- | --- | --- |
| Gemma 4 E4B, MLX 4-bit | 40/40 after two repairs | Invented mock types and ran out of tokens on the entry point |
| Gemma 4 12B, GGUF Q8_K_XL | 40/40 after two repairs | Compiled, but its retry test expected space in a full queue |
| Muse Glimmer 1.5 30B, MLX 4-bit | 40/40 on first build | 48/48 including eight model-written tests |

The 40 checks covered 36 scaffold tests and four independent cases for eligibility, revision ties, retry order and rejected work. The accepted projects also passed formatting and strict Clippy. Both Gemma sizes needed help locating the intake module. Clippy caught an unused binding in the 12B repair. Muse sorted already ordered IDs in its function body.

**Why keep independent checks?** We deliberately sorted deferred IDs in a copy of Muse’s complete project, breaking retry order. All 44 scaffold and model-written tests stayed green. The architect’s `intake.stop` check caught the fault.

Here is how Muse connected the generated workflow to the local intake module in its complete file.

```rust
pub fn assign_shift(records: Vec<Repair>, bench: &SyncBoundedQueue<u64>) -> Vec<u64> {
    let source = workshop::adapters::MemoryRepairBook { records };
    let result = workshop::workflows::open_shift(&source);
    let (_total, ids) = result.bench_candidates.page("", 0, NonZeroUsize::MAX);
    intake::offer_repairs(ids, bench)
}
```

## Print shop with and without Flatcode

**Where is fine-tuned Gemma?** E4B took a separate [tool selection test](#fine-tuned-gemma-4-e4b-for-tool-selection). It scored 21/24 on structured print shop requests. It did not build the paired apps, so we have no comparable application score for it.

Each model below built a Rust app to search print jobs, schedule work around missing parts and cycles, and calculate prices. A fresh session added pickup search and volume pricing without grader feedback. Both sides received the architect’s plan and acceptance criteria. The assisted side also generated Rust from a prepared blueprint.

Each cell compares **plain Rust → Flatcode** across the build and change. The last column measures how many injected business faults the maintained project’s own tests caught.

| Model | Functional checks | Long chains | Elapsed time | Output tokens | Business faults |
| --- | ---: | ---: | ---: | ---: | ---: |
| Muse Glimmer 1.5 30B, local | 134 → 140 of 140 | 2 → 2 of 2 | 37m 47s → 32m 35s | 27,725 → 20,068 | 10 → 9 of 10 |
| Luna high | 140 → 140 of 140 | 0 → 2 of 2 | 3m 10s → 2m 17s | 8,707 → 5,363 | 7 → 8 of 10 |
| Sol medium | 140 → 140 of 140 | 2 → 2 of 2 | 4m 46s → 3m 25s | 13,173 → 8,412 | 10 → 10 of 10 |

Plain Luna exceeded the 120-second application test limit on a 12,000-job dependency chain at each stage. Sol passed every scored case either way. All projects passed formatting, strict Clippy and their own tests. Every assisted project regenerated its managed files unchanged.

### The scheduler bug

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

### What the architect added

Assisted Muse’s tests missed a fault that discarded declined quotes before selecting the newest revision. The architect’s checks caught it. Together, project and architect tests caught all ten selected business faults in every maintained app. All approaches also passed 13 architect checks, two ordering checks and detected all 18 injected report faults. These cases cover only the behaviors tested.

### Scope and cost

We ran one pair per model on Flatcode `759b3a2`, before the catalog expansion. The 140 functional cases comprise 67 build checks and 73 change checks. Timings include tool use and retries and exclude architecture design and grading. Local Muse ran serially in Unsloth with UD-Q4_K_XL quantization and no generation deadline. The hosted runs stayed within their original 15-minute session limits. Hardware and caching differ across models. We ran no formal proofs or application benchmarks.

[Per-stage data](pressroom.csv) includes reported input, cache hits and output, counting reasoning once within output. Blank fields indicate unavailable or inapplicable measurements. At the rates recorded for this trial, extra input outweighed output savings. Estimated API charges rose from $0.01172 to $0.01254 for Luna and $0.22961 to $0.28613 for Sol. Local usage has no API charge. [Earlier trials](https://github.com/SharurTrading/flatcode-rs/blob/463f6f9c9eb3632a34f29b135af136c4b34aef8b/docs/proof-of-concept.md) used a different handoff.

# Can Flatcode get a print shop running faster?

**Astra finished the first build 78 seconds sooner with Flatcode.** Adding pickup search and volume pricing took 13 seconds longer. Across both stages the blueprint saved 23% of elapsed time and 43% of output tokens. Estimated cost fell 12%, short of our 20% target. Luna avoided a recurring Unicode error with Flatcode, but spent 46% longer and cost 96% more.

## What we measured

Each author started from an empty Rust project. They had to search current jobs, plan production around missing parts and cycles, reconcile conflicting quotes and price scheduled jobs. A fresh maintainer received a hidden change with no grader feedback. Both assisted authors wrote their own blueprint.

| Method | Checks | Review | Build + change | Input (cached subset) | Output | Estimated cost |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna | 140/142 | 6/10 | 331s + 177s | 456,308 (408,143) | 25,642 | $0.02172 |
| Luna + Flatcode | 142/142 | 6/10 | 380s + 359s | 1,700,049 (1,604,367) | 33,918 | $0.04257 |
| Astra | 142/142 | 10/10 | 212s + 72s | 297,730 (271,894) | 10,901 | $0.75149 |
| Astra + Flatcode | 142/142 | 9/10 | 134s + 85s | 376,297 (341,722) | 6,167 | $0.65997 |

**Correctness.** The first stage had 67 independent checks and the second had 73. Each also ran a 12,000-job dependency chain. Plain Luna failed one case twice. Its character-by-character lowercasing misranked Greek words ending in sigma. We carried this regression forward from Soundvault. All eight submissions passed their own tests, formatting and strict Clippy. Each project caught eight initial and ten revised report faults. On ten additional business fault probes after maintenance, both Astra suites caught ten. Plain Luna caught nine and assisted Luna caught seven. Assisted Luna missed reversed job ties, ignored self-dependencies and pickup pagination that always returned page zero.

**Maintainability.** A GPT-6.2 Sol reviewer saw both stages in randomized folders with labels withheld. Generation was recognizable. The reviewer awarded up to two points each for vocabulary, rule placement, idioms and separation, tests and change locality. Assisted Astra came within one point of plain Astra. Both assisted projects included features beyond the brief, such as prefix lookup and mutable indexes under the read-only views. Neither met every target. Luna needed to approach frontier quality, and Astra missed the cost threshold.

## Where the time went

Plain Astra implemented quote reconciliation, graph traversal and ranking. With Flatcode, Astra specified the fields that must agree at the highest quote revision. The compiler supplied the implementation, tests and workflow. The [complete blueprint](../examples/blueprints/pressroom.toml) also shares the current job selection across both searches and scheduling.

```toml
[services.current_quotes]
pattern = "consensus"
record = "Quote"
key = "job"
revision = "revision"
agree = ["cents_per_pack", "accepted"]
```

Both Astra projects kept volume pricing in `costing.rs`. Both calculated the rounded-up discount without overflow using `rate - rate / 4`. The assisted project contained 444 handwritten Rust lines and 59 TOML lines, plus 2,120 generated Rust lines. Plain Astra delivered 759 Rust lines. Counts include tests, comments and blanks.

Astra added pickup search to the blueprint using the existing production policy. Reapplying changed five paths including the tracking file. Luna used existing ranking helpers but wrote a separate pickup module and left the blueprint unchanged. All managed files reproduced exactly. The two assisted maintainers took 85 and 359 seconds respectively.

## What the agents asked for

Astra wanted clearer scheduler errors and an example of sharing a policy between search and scheduling. Luna wanted persistent bindings and an explanation of preview. After the trial we saved the guide in the generated `src/lib.rs`, explained scheduler errors and updated `apply --help`. The reported runs received the earlier terminal guide.

## How to read the numbers

We ran [80cdd4a](https://github.com/SharurTrading/flatcode-rs/commit/80cdd4ab3af99082fcde3de9791acec9be2588d6) once per condition per stage. The assisted projects used borrowed records and printed workflow bindings. The timing includes blueprint design, local retries and feedback. Model sessions and local checks ran concurrently in isolated directories with offline tools and 15-minute limits. There was no comparison against the old compiler on this task. The [Soundvault trial](https://github.com/SharurTrading/flatcode-rs/blob/847cefc45786b8effd665feb8398ecc8794b6814/docs/proof-of-concept.md) used an earlier build and a different brief.

[Run data](pressroom.csv) uses reported tokens, counting reasoning once within output. Standard API dollars per million fresh, cached and output tokens were $0.10/$0.01/$0.50 for [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) at max effort and $8/$0.40/$40 for [GPT-6.3 Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) at high effort. Repricing all input as uncached made assisted Astra 15.6% more expensive. These short-context estimates exclude development, setup, grading and local compute. They are separate from account charges.

# Does an architecture blueprint pay for itself?

**Stop expanding the catalog.** Astra used roughly half the output tokens with Flatcode, but its maintainability score fell two points. Luna cost more and scored one point lower. Only plain Luna missed a supplemental Unicode case.

## One archive, two deliveries

A sound archive needed ranked search, restoration waves, explanations for blocked work and studio charges. Each author started from an empty project. A fresh maintainer then added a listening room and changed the repair rules. Both assisted authors designed their own blueprint. All eight attempts include planning, tool use and local repairs.

| Method | Review /10 | Input (cached subset) | Output | Build | Change | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna | 7 | 578,942 (541,403) | 23,677 | $0.01263 | $0.00838 | $0.02101 |
| Luna + Flatcode | 6 | 1,321,019 (1,237,619) | 22,508 | $0.01846 | $0.01351 | $0.03197 |
| Astra | 10 | 229,766 (206,304) | 9,521 | $0.40291 | $0.24815 | $0.65106 |
| Astra + Flatcode | 8 | 279,829 (253,739) | 4,866 | $0.26371 | $0.24114 | $0.50486 |

**Correctness.** All four passed 64 initial and 69 revised independent cases, including 48 seeded graphs per stage. All passed a separate 12,000-tape chain, formatting, strict Clippy and their own tests. Their tests caught six initial and eight revised report faults each. Eight additional business fault probes also tied. A separate check added after source inspection found a real defect in both plain Luna versions. Lowercasing individual characters missed the Greek title `ΟΣ` when searching for `ος`. The other three lowercased whole words and passed.

**Cost.** Astra saved 48.9% of output and 22.5% of estimated cost. The initial build accounted for 95% of the dollar saving. Repricing all input as uncached made the assisted pair of Astra runs 9.7% more expensive. Luna saved 4.9% of output but cost 52.2% more. It made 73 shell calls against 19, opening dozens of generated files individually on the initial build.

## What changed in the code

Plain Astra extended its search function with a scope and a filter.

```rust
let tapes = current.values().filter(|tape| match scope {
    Scope::Archive => true,
    Scope::ListeningRoom => tape.cleared && !tape.damaged,
});
```

With Flatcode, Astra added a service to the [blueprint](../examples/blueprints/soundvault.toml), included it in the existing workflow and supplied this policy.

```toml
[services.search_listening_room]
pattern = "search"
from = "current_tapes"
text = ["title"]
policy = "can_listen"
```

```rust
pub fn can_listen(tape: &Tape) -> bool {
    tape.cleared && !tape.damaged
}
```

All four workflows selected current tapes once. Replaying each blueprint update reproduced the managed files and preserved existing handwritten code. Astra’s final project had 369 handwritten Rust lines and 40 blueprint lines alongside 1,714 generated Rust lines. Plain Astra shipped 633 Rust lines. Counts include tests, comments and blanks. Each assisted project builds two owned indexes per report. This trial measured no runtime advantage.

## How to read this result

One GPT-6.2 Sol reviewer saw both versions in random order with model and condition labels withheld. The code could reveal generation. It scored business vocabulary, rule placement, separation and idioms, behavior tests and change locality out of two each. Plain Astra kept pricing in restoration and separated graph traversal. Both assisted solutions placed billing in `main.rs`. Assisted Luna also kept an unused queue from the example.

We required a substantial improvement over plain Luna (a rescued stage, two more final faults caught or two review points), with both stages passing and quality within one point of plain Astra. For Astra, we required at least 20% savings with the same quality safeguards. Neither method cleared its full threshold. The later diagnostics did not change the scoring rules.

[Run data](soundvault.csv) uses reported token counts. Estimated standard API dollars per million fresh input, cached input and output tokens were $0.10/$0.01/$0.50 for [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) at max effort and $8/$0.40/$40 for [GPT-6.3 Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) at high effort. Reasoning counts once within output. Setup, engine development, grading and local compute are excluded. These estimates use standard short-context rates and do not measure account charges.

We allowed one hosted attempt per condition and stage, up to 15 minutes each, in isolated directories with offline tools at [b663ddc](https://github.com/SharurTrading/flatcode-rs/commit/b663ddc9d43de2c719ba4d68426b347eab21420e). This was a deliberate fit for the available patterns. No claim about other architectures, local models or long-term maintenance follows from one task.

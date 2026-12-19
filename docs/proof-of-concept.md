# Does a separate Flatcode agent help?

**Terra passed our quality and cost criteria. Luna did not.** With a separate layout agent, Terra scored 7/8 against 5/8 for plain Rust and cost 8.2% less. Luna matched its plain score but needed two repairs and cost 43.2% more. We’re holding off on catalog expansion until both models meet the [criteria](design/evaluation.md#decide-what-to-change).

We asked each model to diagnose a broken package registry. Which dependencies are missing, which packages form cycles, and which healthy packages can still be checked?

| Workflow | Builds | Astra score | Input | Cached portion | Output | Est. cost |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 1 | 6/8 | 59,518 | 50,108 | 6,207 | $0.00455 |
| Luna · direct | 1 | 4/8 | 85,981 | 62,020 | 11,773 | $0.00890 |
| Luna · staged | 3 | 6/8 | 143,292 | 121,669 | 6,260 | $0.00651 |
| Terra · plain Rust | 1 | 5/8 | 53,100 | 48,245 | 1,633 | $0.01543 |
| Terra · direct | 2 | 4/8 | 70,945 | 65,077 | 1,837 | $0.01831 |
| Terra · staged | 1 | 7/8 | 52,879 | 44,285 | 1,575 | $0.01416 |

![Estimated input and output charges and independent review scores for all six runs.](../.github/assets/registry-triage.svg)

**All six final submissions passed.** The 11 independent tests included 4,096 small graphs, a 25,000-package chain and a ring of the same size. Each caller suite and the independent suite caught all six injected faults. Staged Luna passed the behavior tests immediately. Its own test tried to clone a report that lacked `Clone`, then strict Clippy flagged `map_or(false, …)`. Direct Terra fixed a set type and a temporary borrow on its second build.

## What changed in the code

In the [earlier trial](https://github.com/SharurTrading/flatcode-rs/blob/b3f33fcd0d5b024eff6f3b95fb35ae37f3337e97/docs/proof-of-concept.md), the full brief produced two suggestions. The direct workflow took the first, a scheduler. Terra used it to detect duplicates, then wrote its own graph traversal.

```rust
if let Err(support::ChangeScheduleError::Duplicates(ids)) =
    support::plan_records(records, std::iter::empty())
{
    return Err(DuplicateIds(ids));
}
```

For the [staged workflow](../README.md#delegate-a-stage), Luna saw just the opening paragraph and three options. It chose [strongly connected components](../catalog/rust/data/graphs/cycles/strong_components.rs) and a file path. Flatcode exported and checked the module. Fresh business agents received the full requirements, files and API summary. Terra expressed the registry rule directly.

```rust
report.cycles = strong_components(&dependencies)
    .into_iter()
    .filter(|group| group.len() > 1 || group.iter().any(|id| dependencies[id].contains(id)))
    .collect();
```

The staged callers were 79 lines for Luna and 53 for Terra, down from 137 and 100 for plain Rust, excluding tests, comments and blank lines. The unchanged graph module added 144 lines including tests. Both readers found that the callers grouped too many rules into a single test.

## How to interpret the result

We reused the same requirements, isolated workspaces, independent checks and three-build limit. Each submission had a separate Astra high reader with labels withheld. Readers answered five questions and scored naming, rule placement, separation and tests from zero to two each. Code structure could reveal the condition. Staged Luna cost 57.8% less than plain Terra and scored one point higher, but needed three builds to Terra’s one.

The [run data](../.github/assets/registry-triage.csv) includes repairs and charges each staged run the full shared Luna selection (11,633 input, 8,704 cached, 341 output, $0.00055044). Standard API estimates per million uncached input, cached input and output tokens were $0.10/$0.01/$0.50 for [Luna max](https://developers.openai.com/api/docs/models/gpt-6-luna) and $1/$0.05/$5 for [Terra medium](https://developers.openai.com/api/docs/models/gpt-6.1-terra). Cache writes were zero. Output includes reasoning once. The two new [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) reviews cost an estimated $0.16248 separately. Local compute is excluded.

This was one hosted run per condition on a familiar task. The shorter request also ranked the right component first. We cannot isolate the value of the layout model from the change in wording or predict local-model performance.

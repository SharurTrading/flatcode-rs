# Does Flatcode make a correct change cheaper?

> Pause catalog expansion. Supplying a component cut the code agents wrote by 73%, but neither model delivered both features more cheaply with it.

Luna and Terra each built a release planner and a searchable package catalog. We chose tasks with matching components in [the tested revision](https://github.com/SharurTrading/flatcode-rs/tree/edbe9c658262b71c4e6788888de070a52a889307). Each combination ran once, so these results describe a favorable case for reuse.

## What happened

Each row covers both tasks. First pass means the first build cleared the agent’s tests, formatting, strict Clippy and all 12 independent cases for that task. Final allows up to three builds. Spend per accepted change includes failed attempts.

| Model | Workflow | First pass | Final | Output tokens | USD per accepted change |
| --- | --- | ---: | ---: | ---: | ---: |
| Luna | Plain Rust | 2/2 | 2/2 | 20,977 | $0.00713 |
| Luna | Optional CLI | 1/2 | 2/2 | 17,316 | $0.00664 |
| Luna | Sol handoff | 1/2 | 2/2 | 13,447 | $0.02763 |
| Terra | Plain Rust | 2/2 | 2/2 | 4,150 | $0.01754 |
| Terra | Optional CLI | 2/2 | 2/2 | 4,039 | $0.01726 |
| Terra | Sol handoff | 2/2 | 2/2 | 3,313 | $0.04209 |

**All four agents offered the CLI skipped it.** Their results show how much plain Rust runs can vary. Crediting that difference to Flatcode would be misleading.

**Sol chose a component for each task and supplied it to both models.** All four workers read the full generated file. Compared with plain Rust, total worker input grew from 37,737 to 76,140 uncached tokens and from 178,382 to 377,155 cached tokens. Even pricing selection at zero, Luna saved only 1.2% in total and Terra cost 22.6% more.

![Two-task totals. Sol handoffs reduced output but raised estimated costs from $0.0143 to $0.0553 for Luna and from $0.0351 to $0.0842 for Terra.](../.github/assets/registry-comparison.svg)

## What the agent stopped writing

Luna’s plain planner computed how long each remaining path would take, then checked which packages lay on a longest path. This excerpt shows the final comparison.

```rust
let path_through =
    u128::from(finish[index]) + suffix[index] - u128::from(packages[index].cost_ms);
if path_through == elapsed {
    critical.push(packages[index].id);
}
```

With the [scheduler](../catalog/rust/data/graphs/planning/change_schedule.rs) copied into the project, Luna supplied the packages and changes to `schedule_records`. A package with zero slack cannot slip without delaying the release. The caller kept the release policy.

```rust
let critical = schedule
    .times
    .iter()
    .filter_map(|(&id, time)| (time.slack == 0).then_some(id))
    .collect();
```

Across both models and tasks, caller implementations fell from 686 to 188 nonblank lines excluding comments and tests. The work moved into ordinary Rust files. The scheduler export added 1,035 lines and the [search index](../catalog/rust/search/records/indexing/faceted_record_index.rs) added 723, including helpers and tests. Neither needs a Flatcode dependency.

## Could the CLI replace Sol?

In a separate four-run experiment, a script passed each full brief to `flatcode --find -`, exported the first suggestion and supplied a short interface. It found both components. All three agents that submitted code still read the full file.

| Model | First pass | Final | Output tokens | USD per accepted change |
| --- | ---: | ---: | ---: | ---: |
| Luna | 0/2 | 1/2 | 8,893 | $0.01037 |
| Terra | 2/2 | 2/2 | 2,281 | $0.02124 |

Luna submitted no planner, reporting a directory access failure we could not reproduce. Its cost counts. Luna repaired a Rust borrowing error on search. Terra used 45% fewer output tokens than plain Rust but cost 21% more.

## What the checks caught

All 12 main submissions passed the independent cases on their first build. Luna’s optional CLI search needed a second build to remove an unused import. With Sol, Luna took two more builds to correct the expected title order in its own search test and clear a Clippy warning.

We then injected six faults per accepted change into disposable copies. The agents’ suites caught 23/24 with plain Rust, 22/24 with the optional CLI, 22/24 with Sol and 14/18 in the follow-up. Misses included reversed search results and incomplete cycle reports. Independent tests caught all 90. We saw no consistent quality advantage and did no blind readability study.

## How to judge the result

Before the main runs we required the same workflow to use components, cut Luna’s output by at least 25% and cost by at least 20% on **each** task, preserve first-pass and final acceptance, and keep callers readable. Neither workflow cleared the numerical bar.

[Exact run data](../.github/assets/registry-runs.csv) includes all 16 coding runs and two Sol selections. We used hosted [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) at max effort, [Terra](https://developers.openai.com/api/docs/models/gpt-6.1-terra) at medium and [Sol](https://developers.openai.com/api/docs/models/gpt-6.2-sol) at high. Plain workers had no CLI or catalog. Sandboxed sessions blocked access to the repository and other submissions. We graded saved attempts offline with Rust 1.100.1 and fresh build directories.

Standard API estimates per million uncached input, cached input and output tokens were $0.10/$0.01/$0.50 for Luna, $1/$0.05/$5 for Terra and $2/$0.10/$10 for Sol. Output includes reasoning once. Each standalone handoff includes the full selection cost. Counting each shared selection once, all 18 sessions totaled an estimated **$0.2483**, excluding development, review, grading and local compute.

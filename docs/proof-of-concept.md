# Is the scheduler easier to maintain?

> Flatcode earned higher code review scores at similar maintenance cost. Including the original build and component selection put both models over budget.

We took the four accepted release planners from the [original comparison](https://github.com/SharurTrading/flatcode-rs/blob/11e04c0bf7eb1ccc09bc1a9cb27b71282f9066a7/docs/proof-of-concept.md). Luna (max effort) and Terra (medium) each maintained two versions of their own code. One was plain Rust. The other contained [Flatcode’s scheduler](../catalog/rust/data/graphs/planning/change_schedule.rs), selected by Sol (high) and copied into the project as ordinary Rust.

## Five changes to a working planner

Each change started from the previous submission. First we let operators rebuild only on request. Then we added cost overrides, deadline grace, synchronized build waves and escalation of late, critical requests. Each change ran in a fresh isolated session with the same public types, requirements and three-build limit. Independent tests accumulated across changes.

| Workflow | First pass | Reader score | Change output tokens | Change cost | Total cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 5/5 | 6/8 | 17,340 | $0.02028 | $0.02864 |
| Luna · Flatcode | 4/5 | 8/8 | 16,062 | $0.01831 | $0.04398 |
| Terra · plain Rust | 5/5 | 5/8 | 3,714 | $0.06742 | $0.08604 |
| Terra · Flatcode | 5/5 | 6/8 | 4,072 | $0.06871 | $0.10939 |

![Estimated cost of the original build, Sol selection and five changes. Selection accounted for $0.01824 per assisted comparison.](../.github/assets/scheduler-maintenance.svg)

**All 20 changes passed.** On the first build, 19 passed the independent cases and the same 19 passed formatting, Clippy and their own tests. Luna’s assisted planner needed one repair to give the wave start time an explicit integer type. Each final version passed 26 independent cases. All four test suites detected the same six injected faults.

## Where the code differed

Which packages could delay a release? In the original timing mode, Luna’s plain implementation tracked finish times and the longest remaining path for each package.

```rust
let path_through =
    u128::from(finish[index]) + suffix[index] - u128::from(effective_costs[index]);
if path_through == elapsed {
    critical.push(packages[index].id);
}
```

With Flatcode, the caller could ask which packages had no slack.

```rust
let critical = schedule
    .times
    .iter()
    .filter_map(|(&id, time)| (time.slack == 0).then_some(id))
    .collect();
```

The fourth change exposed a limitation. Every job had to wait for the slowest job in the previous wave. Both assisted models passed zero durations to the scheduler to get validated waves, then calculated the actual timing in the caller. The existing [rebuild planner](../catalog/rust/data/graphs/planning/rebuild_plan.rs) ignores unknown requests, which this application must reject.

## What changed after the trial

The harness can now run `flatcode get - --out src/support.rs < brief.md` before starting a model. On the original planner brief it selected the scheduler locally and returned **1,693 bytes** of API and check notes for a **39,802-byte** Rust file. These sizes measure available context. We did not measure how much a model actually read.

The new [planner](../catalog/rust/data/graphs/planning/change_schedule.rs) handles graph validation and ordering independently of timing.

```rust
let inputs = packages.iter().map(|p| (p.id, &p.requires));
let waves = support::plan_records(inputs, changes)?;
```

We adapted copies of both assisted callers to use those waves with their own timing rules. Each passed the original 26 independent cases and Clippy. On [87 saved descriptions](../tests/fixtures/discovery.tsv), the selector picked 61 expected modules, requested clarification on 26 and picked zero wrong modules. These are regression checks on known examples. The cost and review scores above still describe the original trial.

## How we judged quality

Four independent Sol sessions each read one final project without model or workflow labels. The code structure was visible. Readers answered all five behavior questions correctly and located the wave rule and its test. They scored domain names, ease of finding rules, separation of concerns and focused tests from zero to two each.

The difference was organization. Luna’s assisted version isolated synchronized timing in `synchronized_timing`. The plain version kept it inside `plan` with the graph traversal. Terra’s assisted version separated graph mechanics but repeated the deadline calculation. Excluding tests, comments and blank lines, Luna’s caller shrank from 278 lines to 125 and Terra’s from 205 to 103. The unchanged scheduler added 1,035 lines including helpers and tests.

We chose a favorable task with an existing component. This was one sequence per workflow with hosted models and AI readers. Human preference, performance on local hardware and a general correctness advantage remain untested.

## What the cost includes

We set a [10% cost allowance](design/evaluation.md#decide-what-to-change) before the maintenance trial and required quality gains without losing first-pass success. The five changes cost 9.7% less with Flatcode for Luna and 1.9% more for Terra. Including the initial build, repairs and one full Sol selection per assisted workflow raised cost per accepted delivery by **53.6% and 27.1%**, respectively. Both missed the budget. Luna also missed the first-pass requirement.

If selection were free and everything else stayed unchanged, Luna would cost 10.1% less and Terra 5.9% more. That calculation identifies the budget available for selection. It does not demonstrate that automatic selection works.

[Build data](../.github/assets/registry-runs.csv) and [maintenance data](../.github/assets/scheduler-runs.csv) separate uncached input, cached input and output. Output includes reasoning once. Standard API estimates per million tokens in that order were $0.10/$0.01/$0.50 for [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna), $1/$0.05/$5 for [Terra](https://developers.openai.com/api/docs/models/gpt-6.1-terra) and $2/$0.10/$10 for [Sol](https://developers.openai.com/api/docs/models/gpt-6.2-sol). Independent evaluation and local compute are excluded.

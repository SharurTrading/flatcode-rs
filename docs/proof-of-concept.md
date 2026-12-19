# Did Flatcode help the models get the rules right?

**All six final submissions passed the same 11 independent tests.** Each application's own tests caught all six faults we injected. So did the independent tests. This task showed a difference in code quality for Terra, but no advantage in final correctness on the cases we checked.

## Which packages can still run?

We asked each model to diagnose missing dependencies and cycles in a package registry. In one independent case, each arrow means “requires”.

```mermaid
flowchart LR
    A["5 · blocked"] --> B["3 · blocked"] --> C["2 · cycle"]
    C <--> D["1 · cycle"]
    D --> E["4 · ready"]
```

Packages 1 and 2 require each other. Packages 3 and 5 depend on that cycle. Package 4 stays healthy even though a broken package needs it. Reversing the direction of the dependency check would block the wrong packages.

Flatcode's graph module checks mutual reachability on all 512 directed graphs with three nodes. The application still has to classify the packages correctly. Our independent tests checked 4,096 graphs with three declared packages and a possible missing dependency, plus a 25,000-package chain and a ring of the same size.

## What passed on the first attempt?

| Workflow | First behavior checks | First clean build | Final checks | Faults caught by caller | Code review |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 11/11 | 1 | 11/11 | 6/6 | 6/8 |
| Luna · direct | 11/11 | 1 | 11/11 | 6/6 | 4/8 |
| Luna · staged | 11/11 | 3 | 11/11 | 6/6 | 6/8 |
| Terra · plain Rust | 11/11 | 1 | 11/11 | 6/6 | 5/8 |
| Terra · direct | Did not compile | 2 | 11/11 | 6/6 | 4/8 |
| Terra · staged | 11/11 | 1 | 11/11 | 6/6 | 7/8 |

A clean build includes formatting, strict Clippy, caller tests and independent checks. Staged Luna got the behavior right immediately. Its own test tried to clone a report that lacked `Clone`, then Clippy flagged `map_or(false, …)`. Direct Terra fixed a set type and a temporary borrow on its second build.

The injected faults changed duplicate reporting, missing dependencies, self-cycles, cycle order, blocked packages and ready packages. Both staged callers caught the fault that classified blocked packages as cyclic. Neither had a focused test for that rule, so a maintainer would have to untangle a broader scenario.

## What the original tests missed

We injected six more selective faults after scoring. Luna’s plain, direct and staged suites caught 3, 4 and 4. Terra’s caught 4, 3 and 4. The independent suite caught all six in every submission. Every caller suite missed two regressions. A healthy prerequisite could become blocked, and a one-way link could merge two cycles. The original programs handled both cases correctly.

We added both cases to [dependency diagnostics](../catalog/rust/data/graphs/diagnostics/dependency_issues.rs). A single request now includes the graph helpers and their tests.

```sh
flatcode get "missing dependencies and cycles" --out src/dependencies.rs
```

With a manually adapted caller, the exported file passed 14 bundled tests, all 11 independent cases and the two focused regressions. The caller still decides which packages are ready. This replay is separate from the model scores.

## Could Luna use Flatcode with one instruction?

**Yes, with one retry in each run.** Hosted Luna at max effort got the same registry task twice in separate workspaces. Each run used a short instruction without examples or an algorithm hint. Both selected the same graph code and wrote the classification rules themselves.

| CLI version | First request | Input (cached subset) | Output | Builds to pass |
| --- | --- | ---: | ---: | ---: |
| [Earlier](https://github.com/SharurTrading/flatcode-rs/commit/73e6ede3612e75c3556e1f2f19c0a27753449782) | Iterative strongly connected components for dependency graphs | 600,360 (562,897) | 16,884 | 3 |
| [Single command](https://github.com/SharurTrading/flatcode-rs/commit/d2737533e6059e15dc664284d25efbb089f3a8e9) | Components plus propagation of blocked dependencies | 256,733 (231,949) | 10,554 | 2 |

Both first implementations passed all 13 independent cases. Each needed repairs to its own tests. Both final suites caught all six original faults and four of the six harder ones. One run per version cannot establish a token or correctness advantage.

**[Command replays](../tests/get.rs).** The earlier request now exports identical source on the first call. The second run got a scheduler suggestion alongside the graph algorithm. After that run, we added terms for dependency failures. The same request now offers the graph algorithm and the combined diagnostics module, leaving the choice to the agent. We have not measured which one Luna would pick.

## What changed in the code

In the [earlier trial](https://github.com/SharurTrading/flatcode-rs/blob/b3f33fcd0d5b024eff6f3b95fb35ae37f3337e97/docs/proof-of-concept.md), the full brief produced two suggestions. The direct workflow took the first, a scheduler. Terra used it to detect duplicates, then wrote its own graph traversal.

```rust
if let Err(support::ChangeScheduleError::Duplicates(ids)) =
    support::plan_records(records, std::iter::empty())
{
    return Err(DuplicateIds(ids));
}
```

For the [staged workflow](design/development-lifecycle.md#one-stage-three-roles), Luna saw just the opening paragraph and three options. It chose [strongly connected components](../catalog/rust/data/graphs/cycles/strong_components.rs) and a file path. Flatcode exported and checked the module. Fresh business agents received the full requirements, files and API summary. Terra expressed the registry rule directly.

```rust
report.cycles = strong_components(&dependencies)
    .into_iter()
    .filter(|group| group.len() > 1 || group.iter().any(|id| dependencies[id].contains(id)))
    .collect();
```

The staged callers were 79 lines for Luna and 53 for Terra, down from 137 and 100 for plain Rust, excluding tests, comments and blank lines. The unchanged graph module added 144 lines including tests.

## How to interpret the result

We reused the same requirements, isolated workspaces, independent checks and three-build limit. Separate Astra high readers answered five questions and scored naming, rule placement, separation and tests from zero to two each. Labels were withheld, though code structure could reveal the workflow. The scores measure maintainability. They cannot establish correctness.

This was one hosted run per condition on a familiar task. The shorter request also ranked the right component first. We cannot isolate the value of the layout model from the change in wording or predict local-model performance.

## Budget and decision

Terra met the [pilot criteria](design/evaluation.md#decide-what-to-change). It preserved first-pass success and fault detection, earned a stronger review and cost 8.2% less than plain Terra. Staged Luna matched its plain review score, needed two repairs and cost 43.2% more. Catalog expansion remains on hold.

![Estimated input and output charges and independent review scores for all six runs.](../.github/assets/registry-triage.svg)

The [run data](../.github/assets/registry-triage.csv) includes repairs and charges each staged run the full shared Luna selection (11,633 input, 8,704 cached, 341 output, $0.00055044). Standard API estimates per million uncached input, cached input and output tokens were $0.10/$0.01/$0.50 for [Luna max](https://developers.openai.com/api/docs/models/gpt-6-luna) and $1/$0.05/$5 for [Terra medium](https://developers.openai.com/api/docs/models/gpt-6.1-terra). Cache writes were zero. Output includes reasoning once. The two new [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) reviews cost an estimated $0.16248 separately. Local compute is excluded.

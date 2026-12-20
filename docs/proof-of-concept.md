# Did Flatcode help the models get the rules right?

**Luna found the complete index on a fresh task.** Its music storefront passed all 15 independent cases on the first build. We rejected the final submission because it suppressed a warning.

## Did retrieval improve?

We replayed two requests before and after [the retrieval change](https://github.com/SharurTrading/flatcode-rs/commit/87e4e2b863aa993c7485ebdf6e890d18d807f5b2). Each cell shows the first suggestion.

| Luna’s exact request | Before | After |
| --- | --- | --- |
| `ticket word index postings with ranked matching ticket IDs and total count` | `term_scores` | `record_index` |
| `market release search index with ranked paginated IDs` | `search_page` | `record_index` |

Naming ranked IDs and the total count in the index description alone fixed both requests. The ranker also gives required helpers more weight when the component’s own name and purpose match. Across [87 saved briefs](../tests/fixtures/discovery.tsv), correct automatic selections rose from 62 to 63 with no wrong selections. The remaining 24 needed clarification.

The second request came from one fresh hosted Luna max run with the same isolation, time limit and generic instructions as the inbox trial below. We added the [pseudocode guidance and storefront example](../README.md#what-to-tell-your-coding-agent) after this trial. Luna selected the suggested ID and used the full export. Its code handled market licensing, track titles and one-based pages. Clippy flagged unused `get` and `prefix` methods. Luna added a lookup and `#[allow(dead_code)]`.

In a separate replay we replaced only the first build’s exported file with `flatcode get search.record_index --private`. Strict Clippy passed with Luna’s original caller and tests unchanged. Both the final submission and the replay passed eight application tests, 22 bundled tests and 15 independent cases. Each application suite caught all 12 injected faults.

The run took 376 seconds and used 547,149 input tokens (504,455 cached) and 18,829 output tokens. Estimated cost was $0.01873 at the [trial rates](#budget-and-decision). There was no plain Rust comparison.

## Could Luna find and use the private index?

We gave hosted Luna at max effort a fresh support inbox task and the [standard agent instructions](https://github.com/SharurTrading/flatcode-rs/blob/5b61ad1cdb6e81ddd6eb386877a30b836c68244c/README.md#what-to-tell-your-coding-agent). It had 15 minutes, offline tools and no access to the repository, earlier runs or independent tests. We supplied no component name or flag.

Luna read the CLI help and asked for `ticket word index postings with ranked matching ticket IDs and total count`. Flatcode suggested only `search.term_scores`. The complete index ranked tenth. Luna used the scoring helper unchanged and wrote its own ticket storage, ranking and pagination. Clippy flagged an unused `prefix` method. Luna added `#[allow(dead_code)]` to the module.

| Support inbox | Caller lines | Bundled tests | Independent cases | Faults caught by caller tests | Lint rules preserved |
| --- | ---: | ---: | ---: | ---: | --- |
| Luna’s submission | 86 | 7 | 15/15 | 12/12 | No |
| Separate replay with `RecordIndex` | 23 | 22 | 15/15 | 12/12 | Yes |

For the replay we used `flatcode get "fast search" --private` and kept Luna’s seven application tests unchanged. The caller decides which tickets are open and keeps internal notes out of search. The index handles ranking and paging. We counted nonblank, noncomment lines of `feature.rs` before tests. The exported file grew from 193 to 563 lines including tests.

The single hosted run took 363 seconds, used 497,147 input tokens (461,329 cached) and 18,775 output tokens, and cost an estimated $0.01758 at the [trial rates](#budget-and-decision). The reviewer wrote the replay caller separately. This task had no plain Rust comparison.

## Can Luna build search for a tool hire desk?

**One of four assisted runs met the acceptance checks.** Its tests caught 12 of 12 injected faults against 10 for plain Rust. Both accepted solutions passed 15 independent cases. The assisted solution took two repairs and cost 2.99 times as much. Each approach had one run.

A customer wants a drill available at either of two depots. The desk needs accurate counts even when the matching tools span several pages. The agent had to maintain a word index as tools were replaced, hired and returned.

We ran hosted Luna at max effort once per row in fresh workspaces. Each had the same Rust library, brief, 15-minute limit and offline Cargo checks. We kept independent cases and grading feedback out of the workspaces.

| Approach | First build | Final | Faults caught | Input (cached subset) | Output | Estimated cost |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Plain Rust | Clean | Accepted | 10/12 | 166,525 (146,473) | 7,872 | $0.00741 |
| Original guide | Clippy failed | Rejected | 12/12 | 794,927 (750,279) | 23,629 | $0.02378 |
| Short phrase | Test and Clippy failed | Rejected | 12/12 | 403,206 (368,253) | 15,694 | $0.01502 |
| Revised guide and catalog | Import failed | Accepted | 12/12 | 782,165 (737,609) | 20,665 | $0.02216 |
| Module and import hints | Test and Clippy failed | Rejected | 12/12 | 658,064 (610,094) | 18,636 | $0.02022 |

**Why reject green builds?** All five final programs passed the independent cases. So did the four first builds that compiled. When strict Clippy flagged unused methods in a private module, the first two assisted runs removed methods and inherited assertions. The last run kept the file intact but put `#[allow(dead_code)]` on the module. Removing that attribute reproduced both warnings for `get` and `prefix`.

**Did the import hints help?** In the [follow-up](https://github.com/SharurTrading/flatcode-rs/commit/343e71444a181a67b4b114e17b5e988c3d431865), Luna imported the index correctly on its first build. Its own test twice omitted a required zero count. It also copied the query placeholder literally, chose an unrelated task planner and left 598 unused lines in the project. Passing the literal placeholder `FEATURE` now gives guidance without suggestions or file writes.

**Can the index stay private?** Yes. We removed the lint exemption from the last submission and regenerated just the index with [`--private`](../README.md#what-to-tell-your-coding-agent). The two unused methods now compile only for the inherited tests. Luna’s business code stayed unchanged. Strict Clippy, six caller tests, 20 bundled tests and all 15 independent cases passed. The caller tests caught all 12 faults. This replay leaves the original score and cost unchanged.

**What the tests measured.** We injected 12 faults into the application’s search method and counted only failures in each project’s own tests. Plain Rust missed two ways of dropping the tool-kind filter. Our 14 independent cases also missed one of those faults. A supplemental case combining both filters caught it. We ran that case separately on every submission.

**What changed in search.** The short prompt led Luna to a lower-level helper. The original guide and the [revised instructions](https://github.com/SharurTrading/flatcode-rs/blob/50c38693883da97c8bced7291f60f5d3c82d2ee8/README.md#what-to-tell-your-coding-agent) led to the [combined index](../catalog/rust/search/records/indexing/faceted_record_index.rs) after one retry. The original three requests still needed clarification on both CLI versions. Asking for `faceted search index` directly now gets the combined file in one call.

**Decision.** The accepted assisted run fixed an import and exposed the module as public API. Its third build passed formatting, strict Clippy, five application tests and 20 unchanged Flatcode tests. The caller shrank from 132 to 55 lines in `feature.rs`, excluding tests, comments and blanks. The exported module added 723 lines including tests. All four assisted experiments together cost an estimated $0.08119 for one acceptance at the [trial rates](#budget-and-decision). Even the successful run alone missed the [10% budget margin](design/evaluation.md#decide-what-to-change). Keep catalog expansion on hold.

## Which packages can still run?

**All six final package registry submissions passed the 11 independent tests.** Each project’s tests caught all six original faults. We asked each model to diagnose missing dependencies and cycles in a package registry. In one independent case, each arrow means “requires”.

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

## Could Luna find the combined operation?

**Yes, after one retry.** In three follow-up runs, hosted Luna at max effort received the same task in separate workspaces without examples or algorithm hints. Each time it retried with a suggested ID. The last registry instruction asked for all the results together.

| Version | Luna selected | Triage lines | Builds to pass | Input (cached subset) | Output | Estimated cost |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [Earlier](https://github.com/SharurTrading/flatcode-rs/commit/73e6ede3612e75c3556e1f2f19c0a27753449782) | Graph helper | 68 | 3 | 600,360 (562,897) | 16,884 | $0.01782 |
| [Single command](https://github.com/SharurTrading/flatcode-rs/commit/d2737533e6059e15dc664284d25efbb089f3a8e9) | Graph helper | 71 | 2 | 256,733 (231,949) | 10,554 | $0.01007 |
| [Combined request](https://github.com/SharurTrading/flatcode-rs/commit/a6b8d24a67f9ebf92a5b46863046fa3b70782726) | Dependency diagnostics | 33 | 1 | 238,668 (208,334) | 12,585 | $0.01141 |

Luna replaced its own missing-reference checks, cycle grouping and traversal with `let issues = dependency_issues(&requires);`. It kept duplicate handling and readiness rules in the caller. We counted nonblank, noncomment lines in `triage` only. The exported file grew from 144 to 430 lines including tests.

All three first implementations passed 13 independent cases. Only the latest passed its own tests and strict Clippy on the first build, with 14 exported tests and four caller tests. All three suites caught 10 of 12 faults injected at the application boundary, missing the same two regressions.

[Replaying the previous request](../tests/get.rs) moved diagnostics ahead of the helper. The latest wording put diagnostics first even on the previous CLI. One run per version cannot separate the effect of the instructions from the ranking change. Costs use the [same rates](#budget-and-decision) as the original trial.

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

On the registry task, staged Terra met the [pilot criteria](design/evaluation.md#decide-what-to-change). It preserved first-pass success and fault detection, earned a stronger review and cost 8.2% less than plain Terra. Staged Luna matched its plain review score, needed two repairs and cost 43.2% more. Catalog expansion remains on hold.

![Estimated input and output charges and independent review scores for all six runs.](../.github/assets/registry-triage.svg)

The [run data](../.github/assets/registry-triage.csv) includes repairs and charges each staged run the full shared Luna selection (11,633 input, 8,704 cached, 341 output, $0.00055044). Standard API estimates per million uncached input, cached input and output tokens were $0.10/$0.01/$0.50 for [Luna max](https://developers.openai.com/api/docs/models/gpt-6-luna) and $1/$0.05/$5 for [Terra medium](https://developers.openai.com/api/docs/models/gpt-6.1-terra). Cache writes were zero. Output includes reasoning once. The two new [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) reviews cost an estimated $0.16248 separately. Local compute is excluded.

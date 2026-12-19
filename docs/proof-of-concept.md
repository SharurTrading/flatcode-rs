# Does Flatcode improve registry diagnostics?

**Pause catalog expansion.** Both assisted builds passed, but Luna cost 95.9% more and Terra cost 18.6% more than their plain Rust counterparts. Both received lower code review scores. Our fallback picked a scheduler for a task that needed cycle groups.

The task was to group cyclic packages, identify missing dependencies and separate blocked consumers from healthy packages.

| Workflow | Builds | Astra score | Input | Cached portion | Output | Est. cost |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 1 | 6/8 | 59,518 | 50,108 | 6,207 | $0.00455 |
| Luna · Flatcode | 1 | 4/8 | 85,981 | 62,020 | 11,773 | $0.00890 |
| Terra · plain Rust | 1 | 5/8 | 53,100 | 48,245 | 1,633 | $0.01543 |
| Terra · Flatcode | 2 | 4/8 | 70,945 | 65,077 | 1,837 | $0.01831 |

![Estimated API costs split by input and output, with Astra review scores for all four builds.](../.github/assets/registry-triage.svg)

All four final submissions passed **11 independent tests** including 4,096 small graphs, a 25,000-package chain and a ring of the same size. Each caller suite and the independent suite caught six of six injected faults. Only assisted Terra needed a second build. It specified the set’s integer type and fixed a temporary borrow in its chain test. Assisted Luna cost 42.3% less than plain Terra, but scored 4/8 against 5/8.

## Why the choice mattered

We piped the full requirements into `flatcode get -`. Flatcode asked for an ID and offered two choices. Our preselected fallback took the first, [a scheduler](../catalog/rust/data/graphs/planning/change_schedule.rs). The second, [strongly connected components](../catalog/rust/data/graphs/cycles/strong_components.rs), was a closer fit. Luna used the scheduler to identify cycle members, then wrote a second traversal to group them. The scheduler included that operation inside a helper, but its API summary described scheduling.

Plain Terra checked for duplicates while indexing each package.

```rust
if indexes.insert(package.id, index).is_some() {
    duplicates.insert(package.id);
}
```

Assisted Terra invoked the scheduler for that check, then wrote its own graph traversal.

```rust
if let Err(support::ChangeScheduleError::Duplicates(ids)) =
    support::plan_records(records, std::iter::empty())
{
    return Err(DuplicateIds(ids));
}
```

**Separate diagnostic.** Piping just the opening paragraph selected the graph operation directly. We adapted a copy of Terra’s caller by hand. The registry rule became visible in the loop.

```rust
for component in support::strong_components(&requires) {
    if component.len() > 1 || component.iter().any(|id| requires[id].contains(id)) {
        cycle_members.extend(component.iter().copied());
        affected.extend(&component);
        report.cycles.push(component);
    }
}
```

Caller code fell from 96 to 67 lines excluding tests, blank lines and comments. The supplied module shrank from 1,159 to 144 lines including tests. The edited copy passed the same 11 cases and Clippy. This shows the operation fits. Only the four original submissions count toward model results.

## Could a second agent choose better?

In a separate routing experiment, Luna received 41 requests in one message with shuffled candidate descriptions. It replied with a letter or `?` per request. The harness handled lookup and export. On registry triage the agent chose the exact graph operation and the harness returned the same file as the diagnostic.

| Requests | First search result | Specialist |
| --- | ---: | ---: |
| Earlier briefs plus registry triage | 10/11 | 11/11 |
| Saved queries where Flatcode had asked for clarification | 22/26 | 17/26 |
| Unsupported requests correctly declined | 0/4 | 4/4 |

Both matched 32 expected answers. Taking the first result forces a choice. Exact IDs can penalize useful alternatives. The batch used 18,903 input and 2,658 output tokens ($0.00322).

In a [staged handoff](design/development-lifecycle.md#one-stage-three-roles), a fresh Luna session could only propose a component and path or ask a question. It chose the graph operation and `src/graph/strongly_connected_components.rs`. The harness supplied the file. We replayed the edited caller, importing the operation as `dependency_groups`. All 11 cases and Clippy passed. Selection cost $0.00135 (12,071 input and 280 output tokens). We did not measure a new business agent build.

## How we scored it

We fixed the prompt, types, tests, faults, repair limit and [10% cost allowance](design/evaluation.md#decide-what-to-change) before generation. We ran hosted Luna at max effort and Terra at medium once per condition in separate workspaces on [this revision](https://github.com/SharurTrading/flatcode-rs/tree/1ce9220502dd1315cc08b9629361fd3ef1d008b7). Each got up to three builds. Neither could read the repository, other submissions or acceptance tests. Assisted builds received a checked Rust file and API summary. Selection ran locally without an extra model call.

Four separate Astra high sessions each reviewed one final submission without labels or scores. Structure could reveal the condition. Each explained the four behaviors and identified a caller test that would catch a misclassified consumer. They rated names, rule placement, separation and tests from zero to two each. One reader per submission gives a qualitative signal.

[Run data](../.github/assets/registry-triage.csv) includes repairs. Estimates use standard API rates per million uncached input, cached input and output tokens of $0.10/$0.01/$0.50 for [Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) and $1/$0.05/$5 for [Terra](https://developers.openai.com/api/docs/models/gpt-6.1-terra). Cache writes were zero. Output includes reasoning once. The four [Astra](https://developers.openai.com/api/docs/models/gpt-6.3-astra) reviews cost an estimated $0.44640 separately. Local compute is excluded.

The [earlier maintenance trial](https://github.com/SharurTrading/flatcode-rs/blob/1ce9220502dd1315cc08b9629361fd3ef1d008b7/docs/proof-of-concept.md) found higher scores when the scheduler matched the work. Neither experiment measures performance on a local model.

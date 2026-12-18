# Evaluation

> How we will test whether Flatcode makes smaller models produce larger, verified systems with less inference.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## At a glance

```mermaid
flowchart TB
    Tasks["Fixed, held-out tasks"] --> Baseline["Same model without Flatcode"]
    Tasks --> Treatment["Same model with Flatcode"]
    Tasks --> Larger["Larger conventional model"]
    Baseline --> Accept["Independent acceptance"]
    Treatment --> Accept
    Larger --> Accept
    Accept --> Measures["Success, tokens, time, cost, coverage, compliance"]
    Measures --> Report["Compare conditions and report failures"]
```

## Claims to test

The project's practical goals are to reduce generated output, to let smaller models deliver frontier-quality engineering, and to reduce duplicated validation by making registry checks and benchmarks available to consuming projects. The wider claim is that an architecture-first environment lets inexpensive, interchangeable models maintain and evolve a large system.

These are empirical claims. Compilation success alone does not establish them, and a demonstration with a hand-picked task does not establish them. We should define the benchmark before claiming the result.

This document evaluates Flatcode as an engineering environment. [Performance](performance.md) defines how individual snippets declare and measure their own performance; here, performance-budget compliance is an acceptance criterion for the environment's output.

## Metrics

| Metric | Objective |
| --- | --- |
| Snippet reuse rate | Maximize |
| Registry-stage evidence reuse, when chosen | Maximize |
| Unnecessary duplication of snippet checks and benchmarks | Minimize |
| Consumer imports of registry checks and benchmarks | Report separately, not as avoidable duplication |
| Novel code generated | Minimize |
| Output tokens per completed task | Minimize |
| Input context per completed task | Minimize |
| Architectural violations | Minimize |
| Functional correctness | Maximize |
| Required verification coverage | Maximize |
| Required performance-budget compliance | Maximize |
| Performance evidence coverage | Maximize |
| Human intervention | Minimize unnecessary intervention |
| Time to verified implementation | Minimize |
| Cost per verified implementation | Minimize |
| Small-model task completion rate | Maximize |
| Upgrade and maintenance cost | Minimize |

Task success requires more than a build: the independent acceptance criteria must pass, architecture constraints must hold, required performance budgets must be met and required evidence must be current. Tokens spent on failed attempts count. The evaluation also records whether a consumer trusted registry-stage evidence or imported and reran the checks, and which project-stage or target-environment obligations remained. Deliberate imports are reported separately; only duplication a project could have avoided is counted against it.

## Experiments

These are illustrative experiment shapes, not results.

| Experiment | Comparison | Question |
| --- | --- | --- |
| Harness effect | The same model, with and without Flatcode | Does the environment improve verified task success and reduce generated tokens? |
| Capability lift | A larger conventional coding model versus a smaller model using Flatcode | Can the smaller model match or exceed the larger model on supported engineering tasks? |
| Specialist value | Direct typed API versus the natural-language specialist | Does research assistance improve decisions or reduce architect effort? |
| Lifecycle cost | Conventional upgrade versus managed snippet upgrade | Does management stay cheaper as the system evolves? |
| Parallelism | Serial versus parallel slot execution | Does isolated parallel work reduce time and cost without increasing regressions? |
| Performance-aware selection | Exhaustive manual benchmarking versus engine candidate comparison under the same policy | Does the engine choose candidates that meet required budgets with acceptable measurement overhead? |
| Shared validation | Registry-trusted evidence versus imported and rerun checks in a consuming project | Does optional reuse reduce duplicated work without weakening project-stage or target-environment evidence? |

The central comparison holds the model, task, repository snapshot and available tools fixed, and varies the engineering environment. A second comparison varies model size and measures how much of the gap the harness closes.

## Method

1. Define a task suite before running it. Include snippet insertion, component composition, subsystem implementation, bug fixes, refactors and architecture-constrained changes.
2. Fix the repository snapshot, dependency versions, toolchain, model identifiers, prompts and available tools. Record them with each run.
3. Define acceptance criteria independently of implementation agents. Use independent tests, formal evidence, architecture checks and required performance gates; do not accept model-authored tests or benchmarks as sufficient evidence without acceptance.
4. Run the same tasks in each condition, with multiple trials where the model or tools are nondeterministic.
5. Measure task outcome, token generation, context, time, cost, human interventions, verification coverage, performance-budget compliance and architectural compliance from raw records.
6. Include failures. A benchmark that reports only successful runs cannot establish reliability.
7. Evaluate against held-out tasks and held-out registry revisions so memorized repository content cannot masquerade as capability.
8. Report per-task results, aggregate summaries and the analysis method; do not turn synthetic examples into headline claims.

## Threats to validity

- **Task selection.** Hand-picked tasks can make the harness or the baseline look better. Task categories and acceptance should be selected independently.
- **Intent mismatch.** Passing tests or proofs may establish a property the user did not ask for. Evaluate requirement understanding separately from engineering correctness.
- **Leakage.** Registry contents, prior conversations or public solution code can leak into training or prompts. Use pinned snapshots and held-out tasks.
- **Model self-certification.** Tests, proofs or benchmarks written by an implementation agent cannot be the sole evidence for its own acceptance.
- **Measurement noise.** Context windows, hardware, provider throttling and nondeterministic sampling affect token and time measurements. Record conditions and repeat runs.
- **Benchmark environment bias.** Code performance depends on hardware, workload, toolchain and environment. Compare candidates on matched environments, and treat registry reference measurements as informational unless the environments are comparable.
- **Metric gaming.** A candidate can meet a headline latency budget while regressing allocations, tail latency, throughput or other requirements. Acceptance uses the declared workload and full set of required budgets, not one favorable number.
- **Environmental drift.** Toolchain, verifier and dependency versions change results. Pin versions and keep them with the results.
- **Heavy prompt scaffolding.** A large hidden system prompt can distort the baseline. The comparison should isolate the harness's contribution and disclose prompt overhead.

## First measurable slice

After M1, start with the [job list binding](development-lifecycle.md#how-to-brief-the-architect), then a held-out scheduling change in the async job runner. Freeze the tasks, allowed tools, budgets and independent tests first. Include a wrong rounding rule, a zero page size and a changed binding that must invalidate evidence. Use a controlled clock to check just before, at and after the scheduled instant.

Run two available local coding models with and without the scaffold, three paired trials per task and model. Pin model builds, quantization, prompts, hardware, sampling settings and seeds. Use fresh workspaces and alternate run order. Give both arms the same business facts, starting API, independent acceptance and repair budget. In the assisted arm supply the scaffold, proposed binding, protected checks and open slot through the harness API. Label any manual rehearsal separately. It cannot establish engine performance.

Score verified completions first. Count all generated tokens, including repairs and failed attempts, per accepted task. Report zero successes explicitly. Have a reader blind to the condition explain the API, units and failure mode and find the rule and test. Record mistakes and time.

Expand only if both models complete at least one assisted trial per task, with no drop in accepted counts or reader accuracy per model and fewer output tokens per accepted task. If a baseline has no successes, report the difference in completions and repeat before claiming savings. Review the failed bindings, checks, costs and human effort before adding patterns. This pilot tests feasibility. A frontier-quality claim also needs the larger-model comparison.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Task rights | Start with original private fixtures. Public tasks require recorded source, revision, attribution and permission to redistribute inputs, fixtures and results. |
| Q2 · Cost | Separate setup from each run. Report input and output tokens including retries, machine time, provider charges and human minutes. Publish rates for any cost conversion. |
| Q3 · Sample size | No predictive minimum is established. Use the pilot for feasibility. Broader claims require held-out tasks across the categories above and unseen registry revisions. |
| Q4 · Inherited evidence | Count each distinct accepted registry obligation once. Report production cost, avoided work, deliberate reruns and later-stage effort separately. |
| Q5 · Hardware | Compare policies within one hardware and workload profile. Repeat on other targets to detect ranking changes. Limit conclusions to measured environments. |

## Related documents

- [Specialist](specialist.md)
- [Performance](performance.md)
- [Verification](verification.md)
- [Development lifecycle](development-lifecycle.md)

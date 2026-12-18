# Performance

> How snippets declare performance, are measured against protected budgets, and are selected or rejected using benchmark evidence.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

Correctness, architecture and performance are complementary engineering objectives. A correct implementation in the wrong place is not acceptable; a fast implementation that fails its contract is not acceptable; a correct architecture without evidence that it meets its resource budgets is incomplete for the components where those budgets matter.

| Objective | Question | Evidence |
| --- | --- | --- |
| Correctness | Does the implementation satisfy its specification? | Proofs, tests, model checking and other validation |
| Architecture | Does it belong here and interact as intended? | Intended graph, constraints, interfaces and composition |
| Performance | Does it meet its resource and execution budgets? | Declared characteristics, benchmarks and regression comparisons |

## At a glance

```mermaid
flowchart TB
    Candidates["Candidate snippets"] --> Filter["Correctness and architecture filter"]
    Filter --> Measure["Benchmark on declared profile"]
    Measure --> Evidence["Scoped performance evidence"]
    Requirements["Architect budgets and policy"] --> Decide{"Meets policy?"}
    Evidence --> Decide
    Decide -->|Yes| Accept["Select and certify"]
    Decide -->|No| Reject["Reject or leave unresolved"]
```

## Snippet declarations

Performance support is optional and first-class. A snippet can declare performance characteristics and carry executable benchmarks; it remains usable without them. An architect can require benchmarks for a performance-critical component even when the snippet marks them optional. A disabled or informational profile cannot discharge a required budget.

```toml
[performance]
complexity_time = "O(log n)"
complexity_space = "O(1)"
allocates = false

[benchmarks]
framework = "criterion"
source = "benchmarks/search.rs"
required = false

[benchmarks.workload]
collection_sizes = [100, 1000, 10000, 100000]
distributions = ["uniform", "clustered"]
```

Declared characteristics are claims for discovery, compatibility filtering and planning. They are not measurement results. A declaration such as "no allocations" needs evidence appropriate to the claim, through allocation instrumentation, analysis or a benchmark that measures it.

Implementation, validators, tests and benchmarks are versioned together and instantiated from the same parameter bindings. A benchmark cannot bind a different collection, size, type or distribution from the implementation under test and present it as evidence. Benchmark sources, workloads and measurement configuration are part of the snippet package, not an editable project afterthought.

Benchmarks can exist at every architectural level:

| Level | Example measurements |
| --- | --- |
| Function | Execution time, instruction count |
| Data structure | Lookup and insertion speed, memory use |
| Component | Throughput, allocations, contention |
| Subsystem | End-to-end latency, resource consumption |
| Architecture | Scalability, startup time, responsiveness |
| Application | Business-specific performance objectives |

A high-level backend and GUI snippet can include a benchmark of backend throughput while rendering load is applied. That is evidence about the architecture's isolation under the tested workload; it is not evidence for every workload.

## Performance requirements and policies

The architect declares performance requirements independently of the implementation agent.

```yaml
component: execution.risk_engine

performance_requirements:
  allocations_per_order: 0
  p99_latency_ns: 500
  minimum_throughput_per_second: 100000

benchmark_profile:
  hardware: reference_machine
  workload: realistic_order_flow

enforcement: required
```

The engine supports four policies:

| Policy | Behavior |
| --- | --- |
| Disabled | Do not execute benchmarks |
| Informational | Record measurements without gating on them |
| Regression | Reject an unacceptable regression against an agreed baseline |
| Required | Enforce explicit performance budgets before certification |

Omit benchmarks when no measurement would inform a decision or support a claim. Use informational runs for exploration. Performance-critical components can use required budgets or regression gates. The policy belongs to the project's requirements or the component's contract; an implementation agent cannot turn a required policy into informational to make a change pass.

Performance requirements, benchmark profiles, workloads and acceptance criteria are protected specification. Implementation agents may propose optimizations and candidate benchmark programs, but they cannot weaken a budget, change the workload, alter the measurement environment or acceptance threshold used to satisfy it. Candidate benchmarks become required evidence only after independent acceptance.

## Measurement adapters

Benchmark execution is an extensible adapter boundary, separate from verification-tool adapters.

| Tool | Purpose |
| --- | --- |
| Criterion | Statistical timing benchmarks |
| Divan | Microbenchmarks and allocation profiling |
| Iai-Callgrind | Instruction counts and simulated cache behaviour |
| DHAT | Heap allocation profiling |
| Linux perf | Hardware performance counters |
| Custom harnesses | Throughput, tail latency and system-level workloads |

Benchmark frameworks are not runner profiles. Criterion and Divan benchmarks are different source programs; selecting a Divan measurement adapter does not make a Criterion benchmark runnable. A snippet that wants framework portability provides benchmark variants and profiles with comparable workloads and parameter bindings, and the caller selects among the declared variants. External measurement tools can wrap or instrument a declared benchmark where the metric and evidence profile match; they do not replace the benchmark implementation.

The measurement adapter owns tool invocation, configuration, raw logs and normalization of results. The performance domain owns performance requirements, policies and performance-specific evidence semantics; the validation domain owns shared evidence and status rules. The application layer owns measurement orchestration, comparison and gating. The detailed adapter boundary follows [Law 3](../../AGENTS.md): tool specifics stay outside the inner layers.

## Discovery and selection

Performance-aware discovery first applies correctness and architectural compatibility, then compares measured performance against the requested profile. A question such as "find the fastest verified lookup for 10,000 price levels with no lookup allocations" can return a table like this:

| Candidate | Median latency | P99 latency | Allocations | Complexity |
| --- | ---: | ---: | ---: | --- |
| Binary search | 85 ns | 120 ns | 0 | O(log n) |
| Branchless binary search | 62 ns | 90 ns | 0 | O(log n) |
| Eytzinger search | 45 ns | 70 ns | 0 | O(log n) |
| Linear search | 1,200 ns | 1,500 ns | 0 | O(n) |

The numbers are illustrative, not measured results. Results carry the environment and workload under which they were obtained. The specialist may present trade-offs, but evidence is attached to a profile and hardware; a fast result on another machine is not automatically evidence for the deployment environment.

When several snippets satisfy the same functional contract and architectural constraints, the engine can evaluate each candidate's validators and benchmarks and select the best one for the architect's stated objective. The selection is a recorded decision with its constraints, workload and evidence. The model supplies the objective and constraints; it does not need to invent the implementation. Switching to a different candidate is a transaction with its own validation, or an automatic step only where the project's policy explicitly allows it.

## Reproducibility and provenance

Benchmark results carry the same provenance discipline as validation evidence. Record at least:

- CPU architecture and model, memory, storage and relevant accelerator details;
- operating system and kernel, if relevant;
- compiler and toolchain versions, optimization and target flags;
- dependency versions and feature flags;
- benchmark workload, input generation, sizes and distributions;
- parameter bindings and snippet versions;
- measurement tool, version and configuration;
- statistical method, sample counts, warmup and environment controls.

Registry CI/CD can run a snippet's declared benchmarks and publish the results with the package; those receipts are reusable by consuming projects only within the scope they record, as defined in [registry benchmarks and reuse](#registry-benchmarks-and-reuse). Reference measurements are informational unless they were produced on the declared reference environment or a qualified comparable environment. Deployment-specific gates are measured on the declared target hardware. Comparing latency from an Apple M2 Max with an Intel desktop without accounting for the environment is not evidence of a regression or improvement.

Performance evidence becomes stale when any relevant input changes: source, snippet version, bindings, dependencies, toolchain, flags, hardware, workload or configuration. [Verification](verification.md) owns the shared evidence and freshness rules.

## Registry benchmarks and reuse

Registry CI/CD is shared measurement infrastructure. It can execute a snippet package's declared benchmark variants under recorded profiles and environments, and the deterministic engine records the results as scoped receipts pinned with the package. The snippet author supplies benchmark source and workloads; consumers may trust the receipt or import and run the sources themselves, and they do not rewrite the protected sources to fit their own CI. Receipt storage, attestation and trust follow [provenance](provenance.md#evidence-records) and [verification](verification.md#registry-cicd-and-downstream-evidence-reuse).

A project using the pinned snippet can reuse registry benchmark evidence instead of duplicating the snippet's registry-stage benchmark run when its evidence inputs match, or it can import the benchmark sources and run them under its own profile and evidence. Matching covers the package and benchmark variant, parameter bindings, workload, toolchain, build settings, measurement configuration, execution profile, operating environment and hardware. An approved calibration may qualify environments for a reference comparison only. Record that decision and require every other input to match.

| Situation | What the project does |
| --- | --- |
| All inputs match the receipt within its recorded scope | Reuse the receipt as performance evidence for that scope, or import and run the declared benchmark itself; do not duplicate the registry run solely for duplication |
| A target-hardware budget applies, such as a p99 latency gate on deployment hardware | Run the required workload on the declared target hardware. Reference comparisons cannot discharge this obligation |
| Profile, environment, hardware, workload, bindings or another relevant input differs | The receipt is inapplicable or stale; import and run the benchmark under the matching profile, measure the required budget, or leave the obligation unresolved |
| The project does not accept the registry's trust or evidence | Import the protected benchmark sources and record its own execution and evidence; the source is unchanged |

Reuse does not promote a result beyond its scope: a registry measurement from a declared reference environment is not evidence for a deployment environment, and reusable snippet benchmark evidence does not satisfy project-stage performance budgets or application-level workloads. Benchmark source, workloads, budgets and acceptance thresholds remain protected specification. A consumer may import the benchmark sources or add project-specific benchmarks, but it may not reshape the registry workload, weaken the acceptance threshold or present a different environment's result as target evidence.

A reused performance receipt keeps its recorded statistical result, scope and limits. When any relevant input under [reproducibility and provenance](#reproducibility-and-provenance) changes, the receipt becomes stale under the shared freshness rules, and the affected budget must be re-established.

## Protection and certification

A required performance budget is an obligation. The deterministic engine executes the protected measurement or reuses a matching trusted engine receipt within its recorded scope. An implementation that is correct and well-placed but fails a required performance budget is not certified for that requirement.

Performance evidence does not override correctness or architecture. A fast implementation that fails a contract or violates a boundary is still rejected. Conversely, performance gate success does not establish that the architecture's performance promises hold outside the tested profile; claims remain scoped to the workload and environment.

Benchmark workloads, budgets, baseline definitions and acceptance rules are part of the protected specification. The implementation agent may propose optimizations, additional workloads and candidate benchmark code; it may not shape the workload to pass, weaken a threshold or self-certify the result. The deterministic engine controls certification.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Noisy budgets | Predeclare sampling, estimator, interval method, confidence and run limit. Pass only if the entire interval meets the budget. Fail if wholly outside. Overlap or too few samples blocks the claim. |
| Q2 · Regression | The requirement owner sets a meaningful absolute or relative tolerance before the run using user impact and baseline variability. Review it independently. Apply the interval rule to the paired change. |
| Q3 · Reference host | Version the machine image, hardware, power settings and load controls. Calibrate with a fixed workload before runs. Quarantine drift and rebaseline changed profiles. |
| Q4 · Comparability | Require matching inputs by default. Only a protected, independently approved calibration for the metric, workload, tolerance and profiles can qualify a comparison. Never transfer target budgets. |
| Q5 · Analysis | Record an analytical bound as a checked proposition with cost model, assumptions and proof scope. Timing and throughput need measurements. |
| Q6 · Conflicting metrics | Judge each required metric separately. No offsetting a missed allocation limit with faster timing. Conflicting results for the same metric block the claim pending resolution. |
| Q7 · Workloads | Define data, distribution, seeds, setup, operations and units independently of the framework. Pin each driver and verify its workload mapping. |
| Q8 · Selection | Rank compatible candidates automatically. Require an approved transaction for production changes unless protected policy preauthorizes that exact class of switch and all checks pass. |

## Related documents

- [Architecture model](architecture-model.md)
- [Snippets](snippets.md)
- [Semantic editing](semantic-editing.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)
- [Specialist](specialist.md)
- [Evaluation](evaluation.md)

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

Performance support is optional and first-class. A snippet can declare performance characteristics and carry executable benchmarks; it remains usable without them. An architect can require benchmarks for a performance-critical component even when the snippet marks them optional.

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

Most snippets can use informational benchmarks. Performance-critical components can use required budgets or regression gates. The policy belongs to the project's requirements or the component's contract; an implementation agent cannot turn a required policy into informational to make a change pass.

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

The engine can retrieve reference measurements from the registry, but reference measurements are informational unless they were produced on the declared reference environment or a qualified comparable environment. Deployment-specific gates are measured on the declared target hardware. Comparing latency from an Apple M2 Max with an Intel desktop without accounting for the environment is not evidence of a regression or improvement.

Performance evidence becomes stale when any relevant input changes: source, snippet version, bindings, dependencies, toolchain, flags, hardware, workload or configuration. [Verification](verification.md) owns the shared evidence and freshness rules.

## Protection and certification

A required performance budget is an obligation. The engine executes the protected measurement or accepts independently produced evidence that meets its policy. An implementation that is correct and well-placed but fails a required performance budget is not certified for that requirement.

Performance evidence does not override correctness or architecture. A fast implementation that fails a contract or violates a boundary is still rejected. Conversely, performance gate success does not establish that the architecture's performance promises hold outside the tested profile; claims remain scoped to the workload and environment.

Benchmark workloads, budgets, baseline definitions and acceptance rules are part of the protected specification. The implementation agent may propose optimizations, additional workloads and candidate benchmark code; it may not shape the workload to pass, weaken a threshold or self-certify the result. The deterministic engine controls certification.

## Open questions

- What statistical decision rule turns a noisy timing result into pass, fail or unresolved for a required budget?
- Which regression thresholds are meaningful for each kind of workload, and how are they reviewed?
- How should reference hardware be configured and maintained so registry measurements stay comparable?
- Which performance claims can be established analytically rather than empirically, and how are those proofs represented?
- How should allocation and instruction-count measurements be combined with timing when tools disagree?
- Should benchmark workloads be expressed independently of benchmark frameworks so that measurement adapters can generate Criterion, Divan or custom drivers?
- When may automatic candidate selection change production code, and when must it be proposed for approval?

## Related documents

- [Architecture model](architecture-model.md)
- [Snippets](snippets.md)
- [Semantic editing](semantic-editing.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)
- [Specialist](specialist.md)
- [Evaluation](evaluation.md)

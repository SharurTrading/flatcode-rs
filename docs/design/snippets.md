# Snippets

> Recursive, validated and optionally measured building blocks: how snippets compose, are discovered, are versioned and are upgraded.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## At a glance

```mermaid
flowchart TB
    App["Async desktop application"] --> Frontend["Egui frontend"]
    App --> Backend["Async backend"]
    App --> Protocol["Application protocol"]
    Frontend --> Publisher["Command publisher"]
    Frontend --> Consumer["State consumer"]
    Publisher --> Channel["Bounded channel"]
    Consumer --> Snapshot["Atomic snapshot"]
    Backend --> Runtime["Tokio runtime"]
    Backend --> Supervisor["Service supervisor"]
    Backend --> Dispatcher["Command dispatcher"]
    Supervisor --> Lifecycle["Task lifecycle"]
    Supervisor --> Cancellation["Cancellation"]
```

## Recursive composition

A snippet can be implemented by composing other snippets. A high-level snippet declares the architecture, interfaces, contracts and typed slots; child snippets fill those slots; and a child can itself be a composition of smaller snippets. A high-level snippet is therefore a composition graph, not a large template with many blanks.

Each node in the composition above is a snippet instance, a slot or a bound implementation. The parent's contracts and tests cover how the children interact; each child keeps its own guarantees and evidence.

### Typed slots

A slot is the contract between a parent composition and something that fills it. It is not a blank file or an unconstrained template include.

| Slot kind | Accepts | What it produces |
| --- | --- | --- |
| Architecture slot | A compatible architecture snippet, or an explicit sub-architecture | Child nodes, edges and interfaces |
| Implementation slot | Application-specific implementation | Code and candidate evidence |
| Verification slot | A proof or test that an obligation needs | Evidence for a named guarantee |

A typed slot declares its required interface, types, contracts, architectural constraints, allowed dependencies, resource limits and required evidence. The engine filters candidate children before the model sees them. A child that is individually valid but incompatible with the parent's assumptions is not eligible.

### Synchronous and asynchronous APIs

Record completion mode on each operation, port, package variant and binding. Record blocking, cancellation, shutdown, thread mobility and executor requirements separately. A project or selected shape can fix a choice explicitly. Record its origin. Otherwise ask the architect or user at the boundary, even if only one compatible package exists. Internal scheduling stays with the implementer within those limits.

Publish only supported forms. For one capability with shared meaning, pin named variants within the same immutable package and list their contract differences. Give different capabilities separate IDs. A mismatch needs a separately validated bridge, a new variant or an open slot. Never insert a blocking wait or spawn implicitly.

Rust adapters check trait signatures, lifetimes, `Send` when needed and runtime compatibility. Each variant needs its own checks, including applicable cancellation, blocking and failure paths, and its own required measurements. An equivalence claim defines observable results, errors and effects and needs paired checks or proof at that scope. Speed comparisons need comparable profiles and workloads.

## Granularity

Snippets range from lightweight idioms to complete application architectures. They share one conceptual model, but they should not all pay the same packaging overhead.

| Granularity | Example | Expected treatment |
| --- | --- | --- |
| Expression | Checked arithmetic | Lightweight idiom with a minimal manifest, contract and validation |
| Function | Binary search | Verified implementation with call-site obligations |
| Data structure | Ring buffer | Reusable component with fuller validation and configuration |
| Pattern | Actor | Composable pattern with slots and lifecycle rules |
| Subsystem | Service supervisor | Architectural component with child slots and integration tests |
| Application | Async egui application | Architectural skeleton with composed subsystems and lifecycle tests |

### How much validation is enough?

Start with what could go wrong. For each guarantee, name its assumptions, scope, failure cases and required executable checks. Every required check must support a guarantee. The author proposes the checks and an independent reviewer challenges gaps. Combine rows when risks overlap. For each failure, ask which check would catch it. Add a check when the answer is unclear.

| Risk | Evidence to require |
| --- | --- |
| Pure operation | Check normal, boundary and specified error cases. For floor division, check both quotient bounds with a positive divisor. Establish positivity separately at each caller. |
| Broad input space or mutable state | Compare against a reference or property. Exercise legal and rejected transitions, sequences and invariants after failures. |
| Shared state, scheduling or unsafe operations | Cover relevant interleavings, capacity, close, cancellation and cleanup. Add applicable memory checks. Record exploration bounds and remaining assumptions. |
| Architecture | Check ownership, ports and dependencies, then exercise real wiring under load, failure and shutdown. Test cross-component guarantees independently of child checks. |

Use a proof when the contract requires one. Passing samples or bounded exploration supports only the stated coverage. Review the bound code, documentation and executable examples alongside the reusable package. For Rust, apply [the idiom guide](../rust-idioms-and-patterns-review.md) to the implementation, validators and generated output.

Skip timing for a pure helper with no performance promise. A latency, throughput or regression requirement needs a protected workload and threshold at the level of the claim. Measure a queue under contention and a service end to end when those budgets apply. A complexity or allocation bound needs appropriate analysis or instrumentation. See [Performance](performance.md#m1-decisions).

## Validation and execution profiles

A snippet declares the evidence its guarantees need, the required test categories and any capabilities the executor must provide. It should not name a test runner unless the runner's behavior is part of the guarantee. Standard tests remain runner-neutral; a project can select Cargo test, nextest or another supported runner through its verification profile when that runner covers the required categories and capabilities.

Tests, harnesses and validators are protected. Callers adapt through profiles; they do not rewrite checks to fit a runner. Where a tool-specific check or execution capability is required, a snippet may publish validation variants within a version, and the caller selects among declared variants. The rules are in [verification](verification.md#execution-profiles-and-tool-choice).

## Documentation

A snippet carries the public documentation for the interface it introduces: summaries, input descriptions, required error, panic and safety sections, and executable examples. This documentation is versioned with the snippet and rendered using the current bindings. It is not generated by the implementation agent from the finished code, and a snippet without the documentation its public interface requires is incomplete.

Snippet authors write the idiomatic target-language documentation and examples. The engine adds the facts the contract requires, checks that required sections and examples are present and runs documentation examples as tests. Project-specific purpose and domain meaning are supplied as a project overlay, so they survive snippet replacement. Local implementation comments belong to the implementation and cover only the why that is specific to that code. The full policy is in [documentation and comments](documentation.md).

## Performance and benchmarks

Performance support is optional and first-class. A snippet may declare performance characteristics and carry executable benchmarks; it may also omit both. An architect can require benchmarks for a performance-critical component even when the snippet marks them optional.

Benchmarks share the implementation's parameter bindings. They are versioned with the implementation and validation, so a benchmark cannot measure a different workload from the one the snippet promises. Benchmarks may apply at function, data-structure, component, subsystem, architecture or application level, and their results carry the environment in which they were measured.

Performance-aware discovery can filter by declared characteristics and compare measured results for an eligible candidate set. Required performance budgets become obligations for certification. The complete model, including policies, adapters and protected workloads, is in [the performance design](performance.md).

## Discovery and compatibility

A registry is only useful if an agent can find the right snippet without knowing its exact name. The engine filters incompatible candidates before presenting anything to the model, so the model chooses among a handful of relevant options instead of searching a registry.

| Discovery mechanism | Example |
| --- | --- |
| Semantic intent | "Fast search" |
| Capability | "Sorted collection lookup" |
| Type compatibility | A lookup over a slice of `PriceLevel` |
| Contract compatibility | Must not allocate |
| Performance requirement | Logarithmic complexity |
| Measured performance | P99 latency below 500 ns on the requested benchmark profile |
| Architectural compatibility | Backend-only, no dependency on the frontend |
| Dependency compatibility | No new runtime dependency |
| Verification requirement | Formally proven correctness |
| Runner capability | Isolated processes or per-test timeout |
| Resource constraint | Bounded memory |

The hierarchy of capabilities is a navigation aid, and semantic ranking can order ambiguous candidates. Exact filter checks are authoritative: a candidate that violates a hard constraint is excluded, whatever its semantic similarity. Where performance matters, the engine can measure eligible candidates under the requested profile and return results with their environment provenance rather than a model's estimate of speed.

A usable candidate set includes each snippet's stable ID, version, parameters, requirements and evidence, and says why candidates were included or excluded. When nothing matches, the engine reports a missing capability or creates a verification or architecture slot; it does not silently choose a near match. The [specialist](specialist.md) investigates trade-offs among the remaining candidates.

## Versions and upgrades

Published snippet versions are immutable. An instance records its snippet ID, exact version, parameter bindings, instance ID, generation manifest and generation baseline. The project commits that record and pins the resolved packages, bindings, generated artifacts and registry-stage evidence by digest in `.flatcode/snippets.lock`; the pin covers the whole evidence-bearing package, not only implementation bytes. That provenance lets Flatcode find every entity that uses a snippet and act on them together. The records and lock are specified in [provenance and storage](provenance.md#snippet-provenance-and-the-lockfile).

An entity with an active snippet instance is **managed**. A **detached** entity has been deliberately converted to locally owned code: its provenance history is retained, but it no longer receives automatic upgrades or compatibility treatment. Detach is an authority decision, not what happens after an edit, and it does not validate an edit. Filling declared implementation slots is managed composition and links separately identified custom or child entities in a new parent instance. Editing generated code outside an authorized slot produces a `source_modified` finding, and editing protected documentation, validators, contracts or acceptance criteria produces a `protected_artifact_modified` finding.

A `source_modified` finding makes affected inherited evidence not current and requires repair, a new authorized version or variant, or an explicit detach. A `protected_artifact_modified` finding blocks certification until a new authorized version or variant is approved; detach is not a remedy for it. Detach ends current inherited guarantees and evidence; the code becomes project-owned and requires project-stage evidence.

| Operation | Purpose |
| --- | --- |
| Instantiate | Create a new managed instance with no predecessor |
| Upgrade | Adopt a newer compatible snippet version as a new instance |
| Replace | Adopt a compatible alternative implementation as a new instance |
| Reconfigure | Create a new instance with changed parameters and revalidate affected obligations |
| Detach | Assign local ownership and project-stage evidence while retaining provenance history |
| Audit | Find every project, component and entity affected by a version or issue |
| Deprecate | Prevent new instances while existing pinned instances remain |
| Revalidate | Establish fresh evidence for the current instance |

Instance records are immutable. Upgrade, replace, reconfigure and filling a declared implementation slot create a new instance with a `replaces` link; a slot fill creates a new parent composition and links the child or custom entity it introduces. The entity ID stays with the architectural role, the lock entry records the updated slot bindings and child pins, and old evidence remains historical. An upgrade computes compatibility and impact, applies the migration through a transaction, invalidates affected correctness and performance evidence and revalidates. Breaking upgrades require an explicit architectural decision. Snippet authors can publish newer versions and deprecations, but cannot silently change an existing pin. Management labels, conformance findings and evidence freshness are separate; see [management labels and freshness](provenance.md#management-labels-and-freshness).

## Package layout

This example shows the full package. Include optional directories only when used.

```text
snippet/
├── manifest.toml
├── architecture.toml
├── parameters.toml
├── contracts.toml
├── implementation/
├── docs/
│   └── examples/
├── validation/
│   ├── internal/
│   ├── exported/
│   └── composition/
├── benchmarks/
│   ├── workloads/
│   ├── micro/
│   ├── integration/
│   └── baselines/
├── evidence/
│   └── registry/
└── slots/
```

The manifest declares metadata, parameters, contracts and optional performance declarations. Benchmark sources and workloads live in the package, not in ad hoc project scripts. Validation is grouped by the scope it supports; project-level obligations remain part of the project. Registry-stage evidence receipts live under `evidence/` in the package and are covered by its digest; project runs, including reruns at registry stage, live with the project.

## Registry growth

The registry accumulates engineering knowledge. An agent can propose a package offline. Independent review checks its scope and idioms. The deterministic engine executes its required checks. Reference measurements are informational unless the environment and profile match what the project is evaluating.

Automated discovery of repeated implementations across repositories can propose new patterns. A proposal is not a publication: it still needs contracts, parameters, validation, benchmarks where claimed, qualification and independent acceptance. Deprecated snippets stay available for pinned instances, with their deprecation recorded.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Lightweight idiom | Use the same manifest, implementation, validation and evidence minimum. Omit unused topology, slots and benchmark material. Escalate checks with the risks above. |
| Q2 · Language boundaries | Pin each child’s language and adapter. Require an explicit bridge for representation, ownership, errors and lifecycle with integration evidence. Unsupported boundaries stay open. Rust is the first target. |
| Q3 · Upgrades | Treat a major version as an explicit migration. Compare contracts, bindings, dependencies, tools and proof scope. Repin and revalidate affected claims. Never infer verifier equivalence from a version. |
| Q4 · Generation | Start with deterministic, declarative bindings through a pinned, reviewed adapter. Reject arbitrary package code. Verify reproducible expansion and validate the emitted code and checks together. |
| Q5 · Documentation | Keep templates in `docs/` and executable examples in `docs/examples/` when applicable. Reference them from the manifest, bind once and test the rendered examples. |

## Related documents

- [Architecture model](architecture-model.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Documentation and comments](documentation.md)
- [Semantic editing](semantic-editing.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)
- [Specialist](specialist.md)

![Flatcode banner: architecture-first, verification-driven software synthesis](.github/assets/flatcode-banner.svg)

# Flatcode

> Architecture-first, verification-driven software synthesis for small language models.

[![CI workflow status](https://github.com/SharurTrading/flatcode-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/ci.yml) [![PR Gate workflow status](https://github.com/SharurTrading/flatcode-rs/actions/workflows/pr-gate.yml/badge.svg?event=pull_request_target)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/pr-gate.yml) [![Issue Gate workflow status](https://github.com/SharurTrading/flatcode-rs/actions/workflows/issue-gate.yml/badge.svg?event=issues)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/issue-gate.yml)

Flatcode is a software synthesis engine. A human and an architect model describe a system from the top down; a registry of independently validated snippets supplies the established engineering mechanisms; and implementation models spend their effort on the business logic that is genuinely unique.

The name comes from flatpack furniture: a kit of parts and instructions that anyone can assemble. Flatcode applies that idea to software. It is like Lego for code, with architecture, contracts and validation evidence supplied alongside the pieces.

## Documentation

The [documentation hub](docs/README.md) maps the repository's documents and sub-indices. Start with:

| If you want to… | Read |
| --- | --- |
| Understand a mechanism | [Design documents](docs/design/README.md) |
| Know what M1 commits to | [Scope and M1](docs/scope.md) |
| Change the repository | [Repository workflow](docs/workflow.md) and [repository law](AGENTS.md) |
| Write or review Rust | [Rust idioms and patterns review](docs/rust-idioms-and-patterns-review.md) |
| Edit documentation | [Markdown style guide](docs/markdown-style-guide.md) |
| Review a change | [Frontier review checklist](.github/REVIEW_CHECKLIST.md) |
| Browse the source and registry maps | [Sub-indices](docs/README.md#sub-indices) |

## What we are trying to achieve

Flatcode does not distill frontier models into smaller ones. Instead, frontier-authored snippets carry the proofs, tests and benchmarks that apply to them, and the engine composes them. Smaller, cheaper or local models fill the remaining routine implementation slots; a frontier agent can focus on architecture, trade-offs or novel business logic, and frontier tokens are spent on reusable engineering rather than repeated output.

Flatcode has three practical goals:

| Goal | What changes |
| --- | --- |
| Fewer output tokens | Models emit requirements, bindings and unresolved business logic instead of whole implementations; validated snippets supply the rest. |
| Frontier-quality code from smaller models | Idioms, error handling, concurrency, tests and proofs come from frontier-authored snippets and the engine, not from the model's recall. |
| Less duplicated validation | Registry CI/CD validates and benchmarks snippets centrally. Consuming projects can trust that evidence or import and run the checks and benchmarks they choose, instead of duplicating the whole snippet suite in their own CI/CD. |

All three goals come from the same move: shift established engineering work out of generation and into the registry as validated snippets, and let models spend their capacity on the choices that remain. Shared validation extends that move from implementation to evidence: a snippet's checks and benchmarks, like its code, are established in the registry and can be reused within their recorded scope.

Shared registry validation reduces duplicated work; it does not remove project validation or force consumers to use the registry's evidence. For each snippet, a consuming project can either trust the published registry-stage evidence within its recorded scope and trust policy, or import the validation and benchmark sources it wants and run them in its own CI/CD. Both choices are supported. Registry-stage receipts cover only the registry-stage obligations of the pinned package, bindings, environment and profile they record. A project still establishes its instantiation, composition, project-stage acceptance and target-environment performance obligations. A project that imports tests owns their execution and evidence; imported tests remain protected snippet content, and rewriting them is a new version or variant. The rules are in [verification](docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse).

The aim is wider than generating new applications. Flatcode is intended to be the environment in which software is understood, changed, verified, upgraded and retired over its lifetime. Generation is one operation inside that environment, not the definition of it.

> [!IMPORTANT]
> Flatcode is an initial scaffold. The crate shell, CLI option handling, repository laws, layer boundaries and documentation style exist. The snippet registry, registry CI/CD, architecture engine, composition engine, verification system, performance measurement, documentation rendering and inference roles described here are the intended system and are not implemented yet.

The examples in this README use a trading engine: market-data services, independent account ledgers, a risk engine and an execution gateway. Flatcode is not trading-specific; the domain is used because its invariants and failure costs are concrete.

## Rust MVP goal

The post-M1 goal is a Rust MVP: a working snippet generation and validation pipeline plus **250 frontier-validated, composable Rust snippets**. The target is proposed and awaits a later frontier review in [#4](https://github.com/SharurTrading/flatcode-rs/issues/4); it is not part of M1.

![Rust MVP progress: 0 of 250 frontier-validated snippets (0%). The bar is empty, with markers for proof of concept at 50 and MVP at 250.](.github/assets/rust-mvp-progress.svg)

Current: **0 / 250** (0%). Progress advances only when a snippet is accepted under the criteria in [#4](https://github.com/SharurTrading/flatcode-rs/issues/4). Tracked by the [MVP: Rust support milestone](https://github.com/SharurTrading/flatcode-rs/milestone/2).

## The idea

Most software engineering applies a small set of established mechanisms to particular requirements. A state machine is still a state machine when it governs an order lifecycle. A bounded queue is still a bounded queue when it carries execution commands. What changes from system to system is the naming, types, configuration, topology and business rules around those mechanisms.

Flatcode treats the mechanisms as reusable engineering knowledge and the differences as bindings, parameters and business logic. At each level of the design, the architect can select a snippet that satisfies the current requirement. The engine resolves dependencies, binds names and types, composes the chosen pieces and leaves explicit implementation slots where only application-specific logic remains.

The model is not asked to remember how to implement a queue, prove an ordering invariant, write a shutdown test or guess at runtime performance. It is asked to understand the current slot and fill it correctly.

Flatcode treats correctness, architecture and performance as complementary engineering objectives:

| Objective | Question | Evidence |
| --- | --- | --- |
| Correctness | Does it satisfy its specification? | Proofs, tests, model checking and other validation |
| Architecture | Does it belong here and interact as intended? | Intended graph, constraints, interfaces and composition |
| Performance | Does it meet its resource and execution budgets? | Declared characteristics, benchmarks and regression comparisons |

### How a change moves through Flatcode

This is the intended flow for one task. The engine, not the model, controls composition, scheduling and validation.

```mermaid
sequenceDiagram
    participant H as Human and architect
    participant E as Flatcode engine
    participant R as Snippet registry
    participant M as Implementation model

    H->>E: Describe requirements and architecture
    E->>R: Find compatible snippets
    R-->>E: Implementations, contracts, benchmarks and validators
    E->>E: Compose skeleton and open slots
    E->>M: Send one bounded task
    M-->>E: Candidate implementation, tests or proof
    E->>E: Validate, measure where required and certify
    E-->>H: Updated architecture and evidence
```

## What a snippet carries

A snippet is a versioned package, not a code fragment. It can describe anything from one function to an entire application architecture, and it carries what is needed to use it correctly.

| Element | What it provides |
| --- | --- |
| Implementation | Idiomatic code for a reusable mechanism |
| Parameters and bindings | Names, types and configuration that fit it to the project |
| Architecture | Entities, interfaces and relationships it introduces |
| Contracts | Preconditions, postconditions and assumptions |
| Documentation | Idiomatic API summaries, input descriptions, required sections and examples |
| Validation | Executable tests, property checks and formal proofs where they apply |
| Performance | Optional declared time, space, allocation and resource characteristics |
| Benchmarks | Optional reproducible workloads and measurement configurations |
| Slots | Explicit places where application-specific logic remains |
| Provenance | Version, dependencies and the evidence attached to this instance |

Implementation, documentation, validation and benchmarks are versioned together and instantiated from the same bindings. Renaming a symbol or changing a bound is a deterministic configuration change. Changing an algorithm is a new version, and the affected correctness and performance evidence is no longer current.

## Snippets compose recursively

A snippet can be implemented by composing other snippets. A high-level snippet declares roles, interfaces, contracts and typed slots; child snippets fill those slots when their interfaces, types, contracts, dependencies, resources and evidence requirements are compatible. A child can itself be a composition.

```text
Async desktop application
├── Egui frontend
│   ├── Command publisher
│   │   └── Bounded channel
│   └── State consumer
│       └── Atomic snapshot
├── Async backend
│   ├── Tokio runtime
│   ├── Service supervisor
│   │   ├── Task lifecycle
│   │   └── Cancellation
│   └── Command dispatcher
└── Application protocol
    ├── Command types
    └── Event types
```

A high-level snippet is therefore a composition graph, not a monolithic template. Its tests cover the interaction of its children; each child keeps its own validation. Benchmarks compose along the same hierarchy, from function to application.

Slots are typed. An architecture slot accepts a child architecture, an implementation slot accepts application-specific logic, and a verification slot accepts missing proof or test evidence. Compatibility covers interfaces, contracts, ownership and architecture constraints, not just parameter types.

Snippets also vary in granularity. A checked-arithmetic idiom can carry a lightweight package, while a ring buffer, an actor pattern, a subsystem or an entire application carries progressively more structure and validation. The metadata must not become more expensive than the engineering it captures.

The design is specified in [the snippet system](docs/design/snippets.md).

## Business logic is the work

The reusable mechanism stays standard where it can. Naming, type bindings, configuration and business rules give it meaning in the product.

| Reusable mechanism | Example instance |
| --- | --- |
| State machine | `OrderLifecycle` |
| Service supervisor | `MarketDataSupervisor` |
| Bounded channel | `ExecutionCommandQueue` |
| Sorted collection | `PriceLevelIndex` |
| State snapshot | `AccountSnapshot` |
| Event dispatcher | `TradeEventDispatcher` |
| Isolated state owner | `AccountLedger` |
| Rate limiter | `BrokerRequestLimiter` |

The implementation agent's attention belongs on the right-hand column and on the rules that make those instances correct, not on rebuilding the mechanism on the left.

## A simplified Rust snippet

This sketch shows the central exchange. The reusable snippet is deliberately generic: it knows about division, not trading. The trading engine supplies the business meaning through the binding. The example is illustrative and small.

### In the registry

A generic `numeric.floor_div` snippet can carry its formal proof with its implementation:

```rust
use vstd::prelude::*;

verus! {

pub fn floor_div(dividend: u64, divisor: u64) -> (quotient: u64)
    requires
        divisor > 0,
    ensures
        quotient as int * divisor as int <= dividend as int,
        (quotient as int + 1) * divisor as int > dividend as int,
{
    dividend / divisor
}

} // verus!
```

The same package carries reusable tests, such as this property:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn quotient_never_exceeds_dividend(
        dividend in any::<u64>(),
        divisor in 1u64..=u64::MAX,
    ) {
        let quotient = floor_div(dividend, divisor);
        prop_assert!(
            u128::from(quotient) * u128::from(divisor)
                <= u128::from(dividend)
        );
    }
}
```

### In the project

The risk engine binds that snippet under a domain-specific name and input semantics: `contracts_for_budget(risk_budget, risk_per_contract)`. The implementation and proof are emitted with those names:

```rust
use vstd::prelude::*;

verus! {

pub fn contracts_for_budget(risk_budget: u64, risk_per_contract: u64) -> (size: u64)
    requires
        risk_per_contract > 0,
    ensures
        size as int * risk_per_contract as int <= risk_budget as int,
        (size as int + 1) * risk_per_contract as int > risk_budget as int,
{
    risk_budget / risk_per_contract
}

} // verus!
```

It also emits the validation needed for that concrete binding, such as:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn contracts_never_exceed_risk_budget(
        risk_budget in any::<u64>(),
        risk_per_contract in 1u64..=u64::MAX,
    ) {
        let size = contracts_for_budget(risk_budget, risk_per_contract);
        prop_assert!(
            u128::from(size) * u128::from(risk_per_contract)
                <= u128::from(risk_budget)
        );
    }
}
```

The snippet proves the arithmetic relation; the names and the requirement that position size must respect a risk budget come from the trading engine's bindings and architecture. A domain-specific snippet such as a position-sizing rule is a higher-level composition of generic mechanisms like this, not a replacement for them.

The precondition `risk_per_contract > 0` is not proved by the snippet; it becomes a composition obligation at the call site. If the risk engine cannot establish it, the completion claim is blocked. Requirements about application behaviour, such as "no order reaches the gateway without risk approval", are separate obligations, established by composition evidence rather than inherited from this snippet's proof. Generic internal checks can remain referenced in the registry; the project receives the checks its concrete binding needs.

## A high-level example

This walkthrough is illustrative. It shows how a high-level requirement becomes an architecture, and how that architecture is decomposed into smaller pieces without the architect designing every node by hand.

The requirement is a single-process trading engine: market-data services, independent account state, a risk engine, an execution gateway and an egui front end that stays responsive while backend work runs.

The architect selects the high-level snippet `desktop.async.dedicated_runtime`. It contributes the process skeleton and its lifecycle tests: an egui front end on the main thread, a dedicated backend runtime, bounded command channels, immutable state snapshots, supervision, cancellation and graceful shutdown. The engine instantiates the skeleton, compiles it and records the architecture and its open slots:

```text
trading_engine                       desktop.async.dedicated_runtime
├── frontend                         from the architecture snippet
├── backend                          from the architecture snippet
│   ├── supervisor                   from the architecture snippet
│   ├── market_data                  architecture slot
│   ├── risk                         architecture slot
│   ├── execution                    architecture slot
│   └── accounts                     architecture slot
├── infrastructure                   from the architecture snippet
│   ├── command channel              bounded, nonblocking
│   ├── state publication            immutable snapshots
│   ├── cancellation and shutdown    graceful
│   ├── errors                       typed
│   └── tracing                      structured
└── shared domain types              implementation slot
```

The architect fills each architecture slot with a smaller pattern, or with an explicit sub-architecture when no pattern fits. A possible next round:

| Slot | Filled with | Remaining work |
| --- | --- | --- |
| `risk` | `risk.single_threaded_engine` | Risk rules, position sizing, approval requirements |
| `execution` | `execution.order_gateway` | Order state machine, broker adapter, idempotency |
| `accounts` | `account.single_owner_ledger` | Ledger operations, snapshot publication |
| `market_data` | `market_data.provider_service` | Provider adapters, normalization, reconnection |

The pattern names in that table are proposed starters, not committed registry entries. Each expansion introduces its own requirements, child slots and validation obligations. "No order reaches a broker without risk approval" attaches to `execution` and `risk`; if existing snippet evidence does not establish it, the engine creates a verification slot rather than letting an implementation agent assert it.

The architect owns the choice at each architectural slot. The specialist can search, compare and propose candidates first; the engine checks compatibility and contracts; the architect approves or replaces the proposal. Known structures can be expanded from a snippet; new structures remain explicit architecture slots. Implementation stops when each leaf is a validated snippet or a bounded implementation slot.

The first demo stays in one process. Its services are ownership boundaries inside that process, connected by typed messages and immutable snapshots. Service-oriented and distributed deployments can later reuse the same boundaries with a different transport pattern; starting there would add IPC and failure complexity before the foundation is proven.

### First pattern set

The first registry entries should be small, exercise every validation mechanism and compose into the demo above. This is the proposed starting set:

| First pattern | What it exercises |
| --- | --- |
| `numeric.floor_div` | Formal proof and property validation |
| `collections.binary_search` | A precondition-bearing algorithm and concrete instantiation validation |
| `concurrency.bounded_channel` | Loom or Shuttle, Miri and property tests |
| `state.order_lifecycle` | A domain state machine with transition invariants |
| `desktop.async.dedicated_runtime` | High-level composition and UI/backend isolation tests |

The architecture snippet composes supporting patterns: a runtime supervisor, bounded channels, immutable snapshot publication, cancellation and graceful shutdown, typed errors and tracing. Those are built alongside it, not assumed to exist.

## The skeleton is the first milestone

Construction follows a deliberate order:

1. **Requirements.** State the requirements, invariants, acceptance criteria, performance budgets and constraints.
2. **High-level architecture selection.** Choose a high-level architecture snippet, such as the desktop application above, or define the top-level architecture directly.
3. **Recursive decomposition.** Expand architecture slots until each is a child architecture or an explicit gap.
4. **Snippet selection and parameter binding.** Bind the selected snippets to names, types, parameters, performance profiles and contracts.
5. **Compilable skeleton.** Instantiate interfaces, ownership, communication, lifecycle, baseline tests and any required benchmark harnesses.
6. **Baseline validation.** Compile the skeleton, enforce its architectural constraints, pass its lifecycle tests and establish required baseline measurements.
7. **Baseline commit.** Commit the validated skeleton with its architecture graph, open slots and performance baselines.
8. **Slot scheduling.** Derive ready slots from dependencies and schedule independent work in parallel.
9. **Small-model implementation.** Each agent fills one bounded slot without needing to understand the whole application.
10. **Incremental validation and verified commits.** Validate each increment, including required performance budgets, invalidate only affected evidence and commit.

Stage 5 is a real milestone, not a set of empty files. The skeleton establishes interfaces, state ownership, communication and lifecycle before implementation agents begin filling business logic. It includes tests for the architecture's baseline behavior, such as startup, shutdown, command delivery and a responsive front end that does not block backend work, plus the benchmark harnesses required to establish its performance budgets.

A human or architect reviews the skeleton before significant inference is spent on implementation. The baseline commit records the source, intended architecture, snippet instances, open slots and the evidence established so far. Any model or human can resume from that commit and the graph.

### Parallel implementation

Slots are scheduled from the dependency graph. Independent slots can be assigned to several agents at once; each agent receives a bounded context package and an isolated transaction. The engine detects overlapping changes and validates the merged result. An agent cannot write outside its assigned slots. The workflow is detailed in [semantic editing](docs/design/semantic-editing.md).

### Completeness gates

A skeleton is not a finished application. Unimplemented capabilities remain explicit architecture, implementation or verification slots; capabilities that are not ready can be disabled safely. A completion claim for a component requires its declared obligations, including required performance budgets. A release requires no open release-blocking slots, no stale required evidence or unmet performance budget and no hidden disabled capability that the release claims to provide. Placeholder values and `todo!` on production paths are not a substitute for an implementation.

The complete flow is specified in [the development lifecycle](docs/design/development-lifecycle.md).

## The architecture is the memory

Every node in the architecture graph has a stable identity, a purpose, interfaces and validation requirements. The graph connects requirements and decisions to snippet instances, implementation slots and evidence. A task therefore depends on the project's recorded state, not on a previous conversation.

Every meaningful source entity also has a stable identity and an architectural owner: modules, functions, structs, enums, traits, trait implementations, constants, statics and important state objects. Local variables and expressions are ephemeral. The hierarchy answers "who owns this"; the relationship graph answers "what does it touch".

| Identity | Purpose |
| --- | --- |
| Stable entity ID | Permanent reference for contracts, evidence and relationships |
| Architectural address | Human-readable location such as `execution.risk_engine` |
| Language symbol path | Language-level name, such as a Rust path |
| Source location | Current file and span |
| Snippet instance ID | Provenance for the implementation that currently fills the role |

The stable ID is not the name, architectural address, language path or file location. Those change as a system is refactored; the ID persists through semantic moves and renames. A function that moves to another file is still the same architectural entity. Replacing its implementation with another snippet version updates provenance without changing the entity's role. Out-of-band edits are reindexed and reconciled, as described below.

### Provenance is part of the repository

The graph is not a transient local database. Canonical project records and a snippet lockfile live in `.flatcode/` beside the source and are committed with it. Project-level generated and adopted entities carry a minimal stable-ID marker in source, and a local index combines the committed records with observed source facts into the queryable graph. The index can be deleted and rebuilt, so cloning the repository restores purpose, ownership, provenance, bindings and evidence without the original machine or model. Evidence is a receipt, not a stored certificate: certification is recomputed from current inputs and accepted evidence.

| Storage | Role | Committed to Git |
| --- | --- | --- |
| Project records and snippet lockfile | Declared architecture, identity, bindings, contracts, decisions, transaction claims and exact snippet package pins | Yes |
| Source and ID markers | Implementation and stable entity anchors | Yes |
| Evidence receipts | Scoped validation results and artifact references | Yes |
| Local index | Query projection, observed facts and verification cache | No |

Observed locations, signatures and call relationships are authoritative only when re-extracted, not persisted as current facts; committed source bindings are recovery hints. A marker is a hint, not proof: removed, duplicated or conflicting markers are reconciled or reported as drift. Code that diverges from its generated implementation makes its inherited evidence not current until it is repaired, replaced or detached. The storage model, merge rules and query guarantees are in [provenance and storage](docs/design/provenance.md).

An agent can complete a task, commit it and stop. The next agent, or a human, can recover the same state from the architecture. The graph is also the map the human navigates, from the whole system down to a function. The full model is in [the architecture design](docs/design/architecture-model.md).

## The architecture is enforced

Architecture constraints are executable rules, not documentation. Examples include:

- The front end cannot depend on the broker gateway.
- Every order must pass through the risk engine.
- The account ledger exclusively owns account state.
- Market data cannot mutate account state.
- The domain cannot depend on infrastructure.
- The risk engine must not allocate per order and must meet its p99 latency budget.

The engine checks a proposed change before applying it and rejects a prohibited dependency, ownership violation or incompatible interface. A deliberate architectural change needs the appropriate human or architect approval and becomes the subject of its own transaction.

Some constraints are structural and can be checked from the graph. Others, such as "no order reaches the gateway without risk approval", are behavioral and require proofs, tests or runtime validation. Performance requirements are enforced through measured benchmarks at a declared workload and environment. The engine records which kind of enforcement a constraint has; it never presents a graph check as a proof of behavior. The enforcement model is in [the architecture design](docs/design/architecture-model.md).

## Source and architecture stay in sync

The intended architecture is authored and approved by humans and architects. Observed architecture is derived from the source, tests and dependencies. Reconciliation compares them.

| Representation | Authority |
| --- | --- |
| Intended architecture | The design the project means to have |
| Observed architecture | What the current source contains |
| Reconciliation | The engine's comparison of the two |

Human IDE edits, conventional coding agents, Git merges and generated updates all change the observed architecture. The engine reindexes and reports new or removed entities, changed interfaces, unauthorized dependencies, edits to managed snippet implementations and invalidated evidence. It never silently rewrites intended architecture to match the source. Drift becomes a diff with explicit choices: adopt the change, restore the intended design or supersede the design through an approved transaction.

A conventional agent may edit source directly, but that is an external change and is reconciled rather than exempted. See [the architecture design](docs/design/architecture-model.md) and [the development lifecycle](docs/design/development-lifecycle.md).

## Semantic operations, not text patches

Agents primarily change software through semantic operations. The engine resolves names, scopes, imports, dependencies and formatting, and records the effect on the architecture.

| Operation family | Examples |
| --- | --- |
| Snippet | `snippet.search`, `snippet.inspect`, `snippet.instantiate`, `snippet.replace` |
| Architecture | `architecture.inspect`, `architecture.connect`, `architecture.move` |
| Symbol | `symbol.rename`, `symbol.bind`, `symbol.inspect` |
| Slot | `slot.resolve`, `slot.decompose` |
| Verification | `verification.run` |
| Performance | `benchmark.run`, `benchmark.compare` |
| Transaction | `transaction.commit` |

An instantiation request names the target entity and bindings, not lines of source:

```yaml
operation: snippet.instantiate
snippet: collections.binary_search
target: market_data.orderbook.find_price
bindings:
  collection: price_levels
  target: requested_price
  result: price_level_index
```

The engine applies the AST change, instantiates the snippet's validators, updates provenance and invalidates affected evidence. The model does not generate source merely to rename an object or insert an established implementation. Application-specific logic still enters through implementation slots; that is the generation that remains.

A set of operations is applied as a transaction over architecture, source and evidence. It is planned, checked, applied in isolation, validated and then committed or rolled back as one unit. Required benchmark acceptance is part of that validation where a performance budget applies. See [semantic editing](docs/design/semantic-editing.md).

## Finding the right snippet

A registry is useful only if an agent can find the right snippet without knowing its name. The engine filters candidates before the model sees them, so the model chooses among relevant options rather than searching tens of thousands of entries.

| Discovery mechanism | Example |
| --- | --- |
| Semantic intent | "Fast search" |
| Capability | Sorted collection lookup |
| Type compatibility | A lookup over a slice of price levels |
| Contract compatibility | No allocation |
| Performance requirement | Logarithmic complexity |
| Measured performance | P99 latency below a requested profile budget |
| Architectural compatibility | Backend-only |
| Dependency compatibility | No new runtime dependency |
| Verification requirement | Formally proven correctness |
| Runner capability | Isolated processes or per-test timeout |
| Resource constraint | Bounded memory |

Capability hierarchy and semantic ranking help navigate; hard constraints are checked exactly. The engine excludes an incompatible candidate even when it looks semantically close, and reports why. For performance-sensitive choices, it can measure eligible candidates under the requested profile and return measured results with their environment provenance. When nothing matches, it reports a missing capability or creates an explicit slot rather than silently choosing a near match. The specialist investigates trade-offs among the remaining candidates.

The discovery model is in [the snippet system](docs/design/snippets.md) and [the performance design](docs/design/performance.md).

## Built for small models

A small model does not need the whole application in context. The engine constructs a bounded task package from the current slot: the relevant architecture, symbols, interfaces, snippets, constraints and required validation. A 100K-token context window is headroom, not a requirement.

These are design targets, not measured results:

| Task | Target working context |
| --- | ---: |
| Rename and bind snippet parameters | 500–2,000 tokens |
| Implement a function | 2,000–5,000 tokens |
| Compose a component | 5,000–15,000 tokens |
| Implement a subsystem | 10,000–30,000 tokens |
| Complex architectural investigation | 30,000–100,000 tokens |

The engine also minimizes what the model writes. Infrastructure, error handling, concurrency, tests and proofs are instantiated from snippets. The model contributes the unresolved logic, its bindings and any candidate evidence it is qualified to produce. A subsystem that would conventionally take thousands of lines of generated infrastructure should mostly be composed, not generated. Performance choices likewise come from declared characteristics and measured benchmark evidence, not from the model's estimates of speed.

## Who does what

| Participant | Responsibility |
| --- | --- |
| Human | Requirements, oversight, performance budgets and design intent |
| Architect model | Architecture, decomposition, performance requirements and difficult trade-offs |
| Specialist model | Optional research: discovery, investigation, comparison, measured performance and context preparation over the engine API |
| Implementation models | Fill narrowly scoped slots and contribute candidate tests, proofs or benchmarks |
| Deterministic engine | Construction, indexing, validation, measurement, scheduling, certification and enforcement |

Roles are responsibilities, not a fixed model assignment: a frontier agent can take the architect or specialist role, or work on business logic that needs stronger reasoning, while cheaper or local models fill the remaining implementation slots.

The engine is the stable product; model providers are replaceable clients. The direct typed API works without any inference model, and a generic model can fill the specialist role before a fine-tuned one exists.

## The specialist research agent

The specialist is an optional autonomous research agent, not a single lookup wrapper. Given a natural-language request, it can run several engine queries, inspect candidates, contracts, performance evidence and missing capabilities, and return a compressed brief.

| Interface | Purpose |
| --- | --- |
| Direct typed API | Precise deterministic operations |
| Natural-language specialist | Multi-step investigation and recommendations over the same operations |

Both interfaces use the same engine operations. The specialist has no privileged path around validation, permissions or transactions; its proposals are applied separately.

A useful brief states candidate architectures, compatible and incompatible components, established guarantees, assumptions not yet verified, measured performance, missing capabilities, unresolved parameters and the architectural decisions that deserve stronger reasoning. Every claim references engine records rather than being asserted from model memory.

For a performance-sensitive request, the specialist does not estimate speed from complexity labels. It filters candidates for correctness and architectural compatibility, checks benchmark evidence on a compatible environment and workload, and can request measurements for eligible candidates. It reports the profile and environment with the result and does not present measurements from unrelated hardware as evidence for the target environment. The benchmark design is in [the performance design](docs/design/performance.md).

Fine-tuning comes later, and it targets engine operation rather than distilling a coding model. A generic model can fill the role first; a specialist trained for the job learns to operate the engine, plan queries and benchmark profiles, and escalate, not to memorize registry contents. The design is in [the specialist document](docs/design/specialist.md).

## Correctness is part of the artifact

A snippet carries the correctness evidence appropriate to its properties: formal proofs where the implementation fits a verifier's model, bounded checks, property tests, unit tests, concurrency exploration and fuzzing where they apply. Tests never replace a proof that a requirement calls for, and a timeout never counts as a pass.

Validation has four stages: evidence shipped with the snippet, evidence for the concrete instantiation, evidence that appears when components are composed, and evidence required by the project's own guarantees. Caller preconditions and cross-component invariants are obligations in their own right. No local proof discharges them by default.

Registry CI/CD is the shared execution route for the first stage. It runs the required registry-stage checks and benchmarks for a published package under a recorded profile and environment, and the engine records the resulting receipts with the package for the lockfile to pin. A project that instantiates the package with matching inputs can trust those receipts for the snippet's registry-stage obligations, so it does not rewrite or rerun the snippet's required registry-stage checks and benchmarks. Alternatively, it can import the validation and benchmark sources and run them itself, owning that execution and evidence. Registry evidence does not cover the other three stages: instantiation, composition and project acceptance still require their own evidence, and trust, attestation, scope and staleness rules apply. This is not a claim that projects need no tests; it is a claim that they can avoid duplicating the snippet's registry-stage validation while retaining every project-stage obligation. See [verification](docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse).

Specifications, required checks and acceptance criteria are protected and established independently of implementation agents. Implementation agents may contribute exploratory tests, regression tests and formal proofs against those specifications, but they cannot change the proposition being proven, weaken the criteria or certify their own work. The deterministic engine executes the required validators and alone determines certification. Evidence is tied to its inputs and becomes stale when any of them changes.

### Test runners are execution profiles

A caller can select a test runner such as `cargo nextest` through a project verification profile. The runner executes the snippet's tests without rewriting them. The snippet declares the required test categories and runner capabilities, such as isolated processes or per-test timeouts; the engine checks that the selected runner covers them. A required category the runner does not execute must be run through another capable tool, or the profile is incomplete. The tests, harnesses and validators remain protected: changing them to suit a runner is a new snippet version or variant, not caller configuration. Application-specific acceptance tests may be added independently, but they do not replace required evidence.

Tool-specific checks are not runner choices. A Verus proof, a Kani bounded proof, a Loom model check or a Miri execution is a required evidence class; another test runner cannot substitute for it. Runner version, configuration, timeouts, retries and filters are recorded as evidence inputs. A retried pass is not silently treated as a clean first-attempt pass, a timeout is not a pass, and changing the profile makes the affected evidence stale. The rules are in [verification](docs/design/verification.md#execution-profiles-and-tool-choice).

### Verification is incremental

Every result records its inputs: source and specification hashes, snippet version and bindings, dependencies, toolchain, test runner and execution profile, coverage, feature flags and build settings, verifier configuration, environment and assumptions. When an input changes, only evidence that depends on it becomes stale. A changed function invalidates its own evidence, then dependent contracts, composition arguments and affected integration tests; unrelated evidence is retained and reused. Cached results are valid only for exactly those inputs. A registry-stage receipt reused from registry CI/CD is current only for the inputs and scope it records.

Results carry explicit states. A proof, a bounded proof and a passing empirical check remain distinct; failed, stale, pending, unsupported, timed-out, errored and blocked obligations never satisfy a required guarantee. Certification is derived from current evidence rather than stored as an approval flag. See [verification](docs/design/verification.md).

## Performance is part of the artifact

Performance is an optional first-class capability, not an afterthought in the manifest. A snippet may declare time and space characteristics, allocation behavior, throughput or other resource profiles, and may carry executable benchmarks. An architect can require benchmarks for a performance-critical component even when the snippet marks them optional. Implementation, documentation, validation and benchmarks share the same parameter bindings and are versioned together.

Benchmarks can exist at every architectural level: function, data structure, component, subsystem, architecture and application. A high-level backend and front-end snippet might measure backend throughput while rendering load is applied, giving evidence about the architecture's isolation under that workload rather than a claim about every workload.

The architect can declare performance budgets independently of the implementation agent:

| Policy | Behavior |
| --- | --- |
| Disabled | Do not execute benchmarks |
| Informational | Record measurements without gating on them |
| Regression | Reject an unacceptable regression against an agreed baseline |
| Required | Enforce explicit performance budgets before certification |

Most snippets can use informational benchmarks; performance-critical components can require budgets or regression gates. Performance requirements, benchmark profiles, workloads and acceptance criteria are protected specification. An implementation agent may propose optimizations and candidate benchmarks, but it cannot weaken a budget, reshape a workload or alter the acceptance threshold used to satisfy it.

Benchmarks run through extensible measurement adapters, separate from verifier adapters: statistical timing tools, instruction and cache simulators, allocation profilers, hardware counters and custom harnesses. Results are evidence only for the environment, workload, bindings, toolchain and configuration under which they were measured. They record CPU architecture, compiler flags, dependency versions, operating system, measurement settings and the statistical method. A result from another machine is not automatically evidence for the deployment hardware.

Registry CI/CD can run a snippet's declared benchmarks as shared measurement infrastructure and pin the results with the package. A consuming project can reuse that evidence when the workload, bindings, package pin, toolchain, measurement configuration, profile and environment match, or the project's policy qualifies the environments as comparable. It can also import the benchmark sources and run them under its own profile and evidence. It does not repeat the snippet's benchmark solely to duplicate the registry run. Reuse is scoped: a target-hardware budget, such as a p99 latency gate on deployment hardware, is measured on the declared target hardware where policy requires it, and a result from another machine remains informational. The rules are in [the performance design](docs/design/performance.md#registry-benchmarks-and-reuse).

Test-runner choice and benchmark-framework choice are not the same. Criterion and Divan benchmarks are different source programs; selecting a Divan adapter does not make a Criterion benchmark runnable. A snippet can ship variants for different frameworks with comparable workloads and parameter bindings, and the caller selects among the declared variants. External measurement tools can instrument or wrap a declared benchmark, but they do not replace its implementation. Test and benchmark source remains versioned with the snippet, not rewritten by the caller.

When several snippets satisfy the same functional contract and architectural constraints, the engine can run their validators and benchmarks and select the candidate that best meets the architect's objective. The model supplies the objective and constraints; it does not need to invent the implementation. Candidate comparison and selection are recorded decisions.

A correct implementation that fails a required performance budget is not certified for that requirement. A fast implementation that fails a contract or violates a boundary is still rejected. The design, policies, adapters and reproducibility requirements are in [the performance design](docs/design/performance.md).

## Documentation is part of the interface

Public documentation is generated from the function's purpose and protected contract, not improvised from its implementation. A snippet supplies idiomatic documentation for its mechanism; the project supplies domain purpose and input meanings for the bound interface; the engine renders the result with the current bindings and required sections. The implementation model writes the unique logic and its local "why" comments; it does not have to invent summaries for known mechanisms.

Rust documentation follows rustdoc conventions: `///` for items and `//!` for modules, with a one-sentence summary on the first line and input descriptions in prose. There are no `@param` or `@return` tags. Fallible functions have `# Errors`, panicking functions `# Panics`, unsafe functions `# Safety`, and public examples live under `# Examples` and compile and run. The contract drives these sections; documentation cannot omit or weaken them, and the engine can check required sections, links and examples. Doc examples are tests, so they remain required even when a selected runner such as Nextest does not execute doctests.

Implementation comments explain why, invariants or trade-offs; they do not restate the code. `// SAFETY:` comments and lint-justification comments are required. Provenance and review metadata stay out of prose comments: committed records hold snippet versions and evidence, while a stable-ID marker is a machine-managed anchor that carries only the entity ID. Semantic edits preserve comments attached to entities and regenerate generated documentation; project narrative that must survive snippet replacement is stored as an overlay. See [documentation and comments](docs/design/documentation.md).

## Snippet lifecycle and upgrades

Published snippet versions are immutable. Every instance records its snippet ID, exact version, bindings and lineage, and the project pins the whole evidence-bearing package in a committed lockfile, so Flatcode can audit which projects and entities use a version and act on all of them. Instance records are immutable: upgrade, replace, reconfigure and slot fill create a new instance while the entity ID stays with its role.

A managed entity stays linked to its snippet and can be upgraded or reconfigured; filling a declared slot is managed composition with separately identified custom code in a new parent instance. A detached entity has been deliberately converted into locally maintained code; it keeps its provenance but no longer receives automatic upgrades, and its current inherited guarantees and evidence end, so project-stage evidence is required. Detach is an authority decision, not an edit remedy. The available operations include instantiate, upgrade, replace, reconfigure, detach, audit, deprecate and revalidate. A breaking upgrade requires an architectural decision. Editing generated code outside an authorized slot breaks provenance: the engine reports `source_modified` and makes the affected inherited evidence not current; it requires repair, a new version or variant, or detach. Editing protected documentation, validators, contracts or acceptance criteria blocks certification until approved and revalidated; detach is not a remedy for that case.

The registry accumulates engineering knowledge over time. A frontier model can author and verify new snippets offline; independent acceptance establishes their evidence and every later agent can use them. Automated detection of repeated implementations may propose new snippets, but a proposal is not a publication: it needs contracts, validation, qualification and independent acceptance. The lifecycle is specified in [the snippet system](docs/design/snippets.md).

## The human view

The GUI is deferred, but its requirements shape the architecture model now: humans and agents must be able to inspect the same information at different levels of detail.

| Zoom level | What the reader sees |
| --- | --- |
| System | Overall application architecture |
| Subsystem | Major responsibilities |
| Component | Interfaces and dependencies |
| Object | Types and state ownership |
| Function | Implementation and contracts |
| Verification | Tests, proofs and outstanding obligations |

Additional views cover data flow, call relationships, dependency graphs, implementation progress, architectural diffs and verification coverage. These are queries over the same model the agents use, not separate diagrams to maintain. The model is specified in [the architecture design](docs/design/architecture-model.md).

## Where the approach stops

Flatcode does not turn every problem into a composition problem. Novel algorithms, ambiguous requirements, architectural trade-offs and behaviour outside a verifier's supported model still require stronger reasoning or human decisions. Formal verification covers defined subsets of a language, not arbitrary programs. A performance measurement is evidence only for its workload, environment and profile; it is not a proof for untested conditions or other hardware. Registry CI/CD does not change those limits: its evidence is a choice, reusable only within its recorded scope, and does not replace project-stage validation or target-environment measurement.

The engine should surface a missing capability or unverified assumption as an explicit slot or obligation. It must not present a gap as solved because no available validator can check it.

## How we will know it works

The three practical goals are empirical claims. Compilation success alone does not establish them. The test is controlled comparison on identical tasks: the same model with and without Flatcode, and a smaller model using Flatcode against a larger conventional coding model. Shared validation is measured by the snippet validation and benchmark effort that consuming repositories avoid while they still establish their own project-stage and target-environment evidence, and by the registry CI/CD effort that produces the reusable receipts. A consumer that imports and reruns the checks instead of trusting the registry's evidence is making a valid choice; its deliberate reruns are reported separately and are not counted as avoidable duplication.

| Metric | Objective |
| --- | --- |
| Snippet reuse rate | Maximize |
| Registry-stage evidence reuse, when the consumer chooses it | Maximize |
| Unnecessary duplication of snippet checks and benchmarks | Minimize |
| Consumer imports of registry checks and benchmarks | Report separately, not as avoidable duplication |
| Novel code generation | Minimize |
| Output tokens per completed task | Minimize |
| Input context per completed task | Minimize |
| Architectural violations | Minimize |
| Functional correctness | Maximize |
| Required verification coverage | Maximize |
| Required performance-budget compliance | Maximize |
| Human intervention | Minimize unnecessary intervention |
| Time to verified implementation | Minimize |
| Cost per verified implementation | Minimize |
| Small-model task completion rate | Maximize |

Task success requires independent acceptance, valid architectural constraints, required performance budgets and current evidence, not merely a build. Tokens spent on failed attempts count. Performance-sensitive tasks also record budget compliance and benchmark overhead. The evaluation also records which required evidence was trusted from registry CI/CD or imported and rerun, and which project-stage or target-environment obligations remained. The benchmark records failures, pins repository, toolchain and model conditions, holds out tasks and registry revisions, and reports per-task results. The method is described in [the evaluation design](docs/design/evaluation.md).

## Design principles

| Principle | Objective |
| --- | --- |
| Lifecycle over generation | Understand, maintain, evolve and verify software over its whole life |
| Architecture first | Every entity has a defined place and purpose |
| Architecture as executable contract | Enforce boundaries, ownership and invariants rather than merely documenting them |
| Composition over generation | Reuse established engineering knowledge |
| Configuration over modification | Preserve validated implementations |
| Business logic over boilerplate | Focus intelligence on unique requirements |
| Verification by construction | Inherit reusable correctness evidence |
| Shared validation | Offer registry checks and benchmarks that consumers can trust or import within their recorded scope |
| Performance as evidence | Select and gate on measured budgets, not estimates of speed |
| Documentation as interface | Render API docs from the contract and purpose; keep examples executable |
| Independent acceptance | Prevent self-certification |
| Context isolation | Make large systems approachable for small models |
| Minimal token generation | Reduce inference cost and latency |
| Model independence | Make intelligence providers interchangeable |
| Human transparency | Make the entire system understandable and navigable |

## The long-term objective

The end state is not a faster way to generate the same software. It is to shrink what must be generated and to provide an environment in which a large system stays understood, changed, upgraded and verified with interchangeable small models. Each established problem encoded in the registry becomes something future agents can compose rather than solve from scratch, leaving generation for genuinely novel requirements. Correctness, architectural fit and measured performance become reusable engineering knowledge rather than claims rediscovered in each project, and the registry's shared validation and benchmark evidence serves every project that chooses to trust or import it within its recorded scope. Creating a new application is one operation in that environment, not its purpose. The three goals above are the practical form of that shift.

## Repository

Flatcode is an initial scaffold. The engine is arranged in four layers, and its snippet content is reserved under the registry. The layer and registry READMEs describe the intended boundaries and ownership of each area; the [documentation hub](docs/README.md) maps the guides, design documents and sub-indices.

### Repository law

[AGENTS.md](AGENTS.md) governs development of Flatcode and is the canonical home of the repository's laws. Agents that use the harness are governed by the harness API, not by `AGENTS.md`.

| Law | ID | Covers |
| --- | --- | --- |
| [Law 1](AGENTS.md#law-1--rust-idioms-and-patterns-style-idioms) | `STYLE-IDIOMS` | All Rust code and Rust snippets follow [the Rust idioms and patterns review guide](docs/rust-idioms-and-patterns-review.md). |
| [Law 2](AGENTS.md#law-2--validation-travels-with-the-snippet-law-validation) | `LAW-VALIDATION` | Validation travels with the snippet. |
| [Law 3](AGENTS.md#law-3--dependency-direction-law-layers) | `LAW-LAYERS` | Dependencies point inward through `domain`, `application`, `adapters` and `interfaces`. |
| [Law 4](AGENTS.md#law-4--module-layout-style-mods) | `STYLE-MODS` | Directory modules use `mod.rs`; it contains only declarations and re-exports. |
| [Law 5](AGENTS.md#law-5--agent-attribution-attr-agents) | `ATTR-AGENTS` | AI-authored GitHub bodies name the agent, exact model and known thinking or effort level. |
| [Law 6](AGENTS.md#law-6--concise-code-and-comments-style-comments) | `STYLE-COMMENTS` | Code names and structure carry the business logic; implementation comments stay concise. |
| [Law 7](AGENTS.md#law-7--issue-and-review-workflow-wf-github) | `WF-GITHUB` | Issues, mandatory labels, pull-request format, CI gates, follow-ups and frontier review. |

### Repository workflow

Issues are the unit of work and follow-ups; `type:*`, `difficulty:*`, `priority:*` and `area:*` labels are mandatory. Pull requests follow the template and pass the CI and PR gates. Architecture, workflow and snippet changes, and changes to the paths listed under [frontier review](docs/workflow.md#frontier-review) (including this README), need a recorded review by a frontier reviewer at Astra 6.3 or better for the exact commit. The process is in [the repository workflow](docs/workflow.md); the review criteria are in [the frontier review checklist](.github/REVIEW_CHECKLIST.md).

[The M1 scope](docs/scope.md) is the current boundary and definition of done. [The first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1) asks a frontier reviewer at Astra 6.3 or better to finalise the scope, goals, CI/CD and small-model experiment ideas. The bootstrap commit was pushed directly at maintainer direction; branch protection is [a tracked follow-up](https://github.com/SharurTrading/flatcode-rs/issues/2).

### Layout

| Path | Responsibility |
| --- | --- |
| [`src/domain/`](src/domain/README.md) | Pure, language-neutral model and invariants: architecture, snippets, validation, performance, slots and symbols |
| [`src/application/`](src/application/README.md) | Use cases and outbound ports: editing, verification, performance, transactions and context |
| [`src/adapters/`](src/adapters/README.md) | Outbound implementations: language, verifier and performance measurement adapters, grouped by language |
| [`src/interfaces/`](src/interfaces/README.md) | Inbound interfaces; currently the CLI |
| [`src/main.rs`](src/main.rs) | Entry point and composition root |
| [`registry/`](registry/README.md) | Snippet packages, grouped by target language |
| [`docs/`](docs/README.md) | Documentation hub: reading order, guides, design sub-index and review documents |
| [`docs/design/`](docs/design/README.md) | Mechanism design documents and their index |
| [`docs/scope.md`](docs/scope.md) | Product scope, M1 scope, definition of done and scope control |
| [`docs/workflow.md`](docs/workflow.md) | Issues, labels, PR format, gates, snippet batches and frontier review |
| [`.github/`](.github/) | Issue and PR templates, workflow policy, gate scripts, CI workflows and README artwork |

### Languages

Language-specific material is grouped under the target language. Rust is the current language; another language adds a subtree in each location without changing the language-neutral core.

| Material | Rust location |
| --- | --- |
| Language adapter | [`src/adapters/languages/rust/`](src/adapters/languages/rust/README.md) |
| Verifier adapters | [`src/adapters/verifiers/rust/`](src/adapters/verifiers/rust/README.md) |
| Performance adapters | [`src/adapters/performance/rust/`](src/adapters/performance/rust/README.md) |
| Snippet packages | [`registry/rust/`](registry/rust/README.md) |

Inference, the native harness, MCP and the GUI are deferred until the engine has a working core. The engine is intended to remain usable without them.

### Development

The crate's minimum Rust version is 1.100.1. With rustup:

```sh
cargo +1.100.1 check
cargo +1.100.1 test
cargo +1.100.1 run -- --help
cargo +1.100.1 run -- --version
```

The crate currently has no dependencies.

## License

Flatcode is currently proprietary software. Copyright (C) 2026 Kevin Monaghan. All rights reserved. See [LICENSE](LICENSE) for the terms; third-party materials remain under their own licenses.

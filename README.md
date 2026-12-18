# Flatcode

> Architecture-driven, verified software composition optimized for small language models.

Flatcode is a software synthesis engine. A human and an architect model describe a system from the top down; a registry of independently validated snippets supplies the established engineering mechanisms; and small implementation models spend their effort on the business logic that is genuinely unique.

> [!IMPORTANT]
> Flatcode is an initial scaffold. The crate shell, CLI option handling, repository laws, layer boundaries and documentation style exist. The snippet registry, architecture engine, composition engine, verification system and inference roles described here are the intended system and are not implemented yet.

## The idea

Most software engineering applies a small set of established mechanisms to particular requirements. A state machine is still a state machine when it governs an order lifecycle. A bounded queue is still a bounded queue when it carries execution commands. What changes from system to system is the naming, types, configuration, topology and business rules around those mechanisms.

Flatcode treats the mechanisms as reusable engineering knowledge and the differences as bindings, parameters and business logic. At each level of the design, the architect can select a snippet that satisfies the current requirement. The engine resolves dependencies, binds names and types, composes the chosen pieces and leaves explicit implementation slots where only application-specific logic remains.

The model is not asked to remember how to implement a queue, prove an ordering invariant or write a shutdown test. It is asked to understand the current slot and fill it correctly.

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
    R-->>E: Implementations, contracts and validators
    E->>E: Compose skeleton and open slots
    E->>M: Send one bounded task
    M-->>E: Candidate implementation, tests or proof
    E->>E: Validate and certify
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
| Validation | Executable tests, property checks and formal proofs where they apply |
| Slots | Explicit places where application-specific logic remains |
| Provenance | Version, dependencies and the evidence attached to this instance |

Implementation and validation are versioned together and instantiated from the same bindings. Renaming a symbol or changing a bound is a deterministic configuration change. Changing an algorithm is a new version, and the affected evidence is no longer current.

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

## The architecture is the memory

Every node in the architecture graph has a stable identity, a purpose, interfaces and validation requirements. The graph connects requirements and decisions to snippet instances, implementation slots and evidence. A task therefore depends on the project's recorded state, not on a previous conversation.

An agent can complete a task, commit it and stop. The next agent, or a human, can recover the same state from the architecture. The graph is also the map the human navigates, from the whole system down to a function.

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

The engine also minimizes what the model writes. Infrastructure, error handling, concurrency, tests and proofs are instantiated from snippets. The model contributes the unresolved logic, its bindings and any candidate evidence it is qualified to produce. A subsystem that would conventionally take thousands of lines of generated infrastructure should mostly be composed, not generated.

## Who does what

| Participant | Responsibility |
| --- | --- |
| Human | Requirements, oversight and design intent |
| Architect model | Architecture, decomposition and difficult trade-offs |
| Specialist model | Optional registry discovery, investigation and context preparation against the engine API |
| Implementation models | Fill narrowly scoped slots and contribute candidate tests or proofs |
| Deterministic engine | Construction, indexing, validation, scheduling, certification and enforcement |

The engine is the stable product; model providers are replaceable clients. The direct typed API works without any inference model, and a generic model can fill the specialist role before a fine-tuned one exists.

## Correctness is part of the artifact

A snippet carries the evidence appropriate to its properties: formal proofs where the implementation fits a verifier's model, bounded checks, property tests, unit tests, concurrency exploration, fuzzing and performance measurement where they apply. Tests never replace a proof that a requirement calls for, and a timeout never counts as a pass.

Validation has three scopes: evidence shipped with the snippet, evidence for the concrete instantiation, and evidence that appears only when components are composed. Caller preconditions and cross-component invariants are obligations in their own right. No local proof discharges them by default.

Specifications, required checks and acceptance criteria are protected and established independently of implementation agents. Implementation agents may contribute exploratory tests, regression tests and formal proofs against those specifications, but they cannot change the proposition being proven, weaken the criteria or certify their own work. The deterministic engine executes the required validators and alone determines certification. Evidence is tied to its inputs and becomes stale when any of them changes.

## Where the approach stops

Flatcode does not turn every problem into a composition problem. Novel algorithms, ambiguous requirements, architectural trade-offs and behaviour outside a verifier's supported model still require stronger reasoning or human decisions. Formal verification covers defined subsets of a language, not arbitrary programs.

The engine should surface a missing capability or unverified assumption as an explicit slot or obligation. It must not present a gap as solved because no available validator can check it.

## Design principles

| Principle | Objective |
| --- | --- |
| Architecture first | Every entity has a defined place and purpose |
| Composition over generation | Reuse established engineering knowledge |
| Configuration over modification | Preserve validated implementations |
| Business logic over boilerplate | Focus intelligence on unique requirements |
| Verification by construction | Inherit reusable correctness evidence |
| Independent acceptance | Prevent self-certification |
| Context isolation | Make large systems approachable for small models |
| Minimal token generation | Reduce inference cost and latency |
| Model independence | Make intelligence providers interchangeable |
| Human transparency | Make the entire system understandable and navigable |

## The long-term objective

The goal is not merely to generate software faster. It is to reduce how much software has to be generated at all, reserving generation for genuinely novel requirements. Each established problem encoded in the registry becomes one that future agents no longer need to solve from scratch.

## Repository

Flatcode is an initial scaffold arranged in four layers. The layer READMEs describe the intended boundaries and ownership of each area.

### Repository law

[AGENTS.md](AGENTS.md) governs development of Flatcode and is the canonical home of the repository's laws. Agents that use the harness are governed by the harness API, not by `AGENTS.md`.

| Law | ID | Covers |
| --- | --- | --- |
| [Law 1](AGENTS.md#law-1--rust-idioms-and-patterns-style-idioms) | `STYLE-IDIOMS` | All Rust code and Rust snippets follow [the Rust idioms and patterns review guide](docs/rust-idioms-and-patterns-review.md). |
| [Law 2](AGENTS.md#law-2--validation-travels-with-the-snippet-law-validation) | `LAW-VALIDATION` | Validation travels with the snippet. |
| [Law 3](AGENTS.md#law-3--dependency-direction-law-layers) | `LAW-LAYERS` | Dependencies point inward through `domain`, `application`, `adapters` and `interfaces`. |

### Layout

| Path | Responsibility |
| --- | --- |
| [`src/domain/`](src/domain/README.md) | Pure, language-neutral model and invariants: architecture, snippets, validation, slots and symbols |
| [`src/application/`](src/application/README.md) | Use cases and outbound ports: editing, verification, transactions and context |
| [`src/adapters/`](src/adapters/README.md) | Outbound implementations: Rust indexing and AST editing, and verifier tool adapters |
| [`src/interfaces/`](src/interfaces/README.md) | Inbound interfaces; currently the CLI |
| [`src/main.rs`](src/main.rs) | Entry point and composition root |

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

### Documentation

Documentation follows [the Markdown style guide](docs/markdown-style-guide.md). Check the Markdown with:

```sh
npx markdownlint-cli2@0.23.3
```

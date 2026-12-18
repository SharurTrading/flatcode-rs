# Snippets

> Recursive, validated and optionally measured building blocks: how snippets compose, are discovered, are versioned and are upgraded.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## Recursive composition

A snippet can be implemented by composing other snippets. A high-level snippet declares the architecture, interfaces, contracts and typed slots; child snippets fill those slots; and a child can itself be a composition of smaller snippets. A high-level snippet is therefore a composition graph, not a large template with many blanks.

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

Each node is a snippet instance, a slot or a bound implementation. The parent's contracts and tests cover how the children interact; each child keeps its own guarantees and evidence.

### Typed slots

A slot is the contract between a parent composition and something that fills it. It is not a blank file or an unconstrained template include.

| Slot kind | Accepts | What it produces |
| --- | --- | --- |
| Architecture slot | A compatible architecture snippet, or an explicit sub-architecture | Child nodes, edges and interfaces |
| Implementation slot | Application-specific implementation | Code and candidate evidence |
| Verification slot | A proof or test that an obligation needs | Evidence for a named guarantee |

A typed slot declares its required interface, types, contracts, architectural constraints, allowed dependencies, resource limits and required evidence. The engine filters candidate children before the model sees them. A child that is individually valid but incompatible with the parent's assumptions is not eligible.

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

The packaging model should make the lightweight cases cheap. Metadata and verification machinery must not become more expensive than the code they govern. Every published snippet still declares what it guarantees and what evidence establishes it; the depth of the package scales with the engineering value.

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
| Resource constraint | Bounded memory |

The hierarchy of capabilities is a navigation aid, and semantic ranking can order ambiguous candidates. Exact filter checks are authoritative: a candidate that violates a hard constraint is excluded, whatever its semantic similarity. Where performance matters, the engine can measure eligible candidates under the requested profile and return results with their environment provenance rather than a model's estimate of speed.

A usable candidate set includes each snippet's stable ID, version, parameters, requirements and evidence, and says why candidates were included or excluded. When nothing matches, the engine reports a missing capability or creates a verification or architecture slot; it does not silently choose a near match. The [specialist](specialist.md) investigates trade-offs among the remaining candidates.

## Versions and upgrades

Published snippet versions are immutable. An instance records its snippet ID, version, parameter bindings and an instance ID. That provenance lets Flatcode find every entity that uses a snippet and act on them together.

A snippet instance is either **managed** or **detached**:

- A managed instance is generated and kept in step by the engine. Its parent relationships and upgrade path remain known.
- A detached instance has been deliberately converted into locally owned code. It keeps its provenance history but no longer receives automatic upgrades and is not treated as a snippet instance for compatibility purposes.

Editing managed generated code directly breaks provenance. The engine invalidates affected evidence and requires repair, a configuration change, an upgrade or an explicit detach; it does not treat the edited body as the published snippet.

| Operation | Purpose |
| --- | --- |
| Instantiate | Create a new managed instance |
| Upgrade | Adopt a newer compatible snippet version |
| Replace | Adopt a compatible alternative implementation |
| Reconfigure | Change parameters and revalidate the affected obligations |
| Detach | Convert a managed instance into locally maintained code |
| Audit | Find every project, component and entity affected by a version or issue |
| Deprecate | Prevent new instances while existing pinned instances remain |
| Revalidate | Establish fresh evidence for a changed instance |

An upgrade computes compatibility and impact, applies the migration through a transaction, invalidates affected correctness and performance evidence and revalidates. Breaking upgrades require an explicit architectural decision. Snippet authors can publish newer versions and deprecations, but cannot silently change an existing instance.

## Package layout

The versioned package keeps implementation, validation, benchmarks and slots together:

```text
snippet/
├── manifest.toml
├── architecture.toml
├── parameters.toml
├── contracts.toml
├── implementation/
├── validation/
│   ├── internal/
│   ├── exported/
│   └── composition/
├── benchmarks/
│   ├── workloads/
│   ├── micro/
│   ├── integration/
│   └── baselines/
└── slots/
```

The manifest declares metadata, parameters, contracts and optional performance declarations. Benchmark sources and workloads live in the package, not in ad hoc project scripts. Validation is grouped by the scope it supports; project-level obligations remain part of the project.

## Registry growth

The registry accumulates engineering knowledge. A frontier model can develop and verify a new snippet offline; independent validation and measurement establish its evidence; the published package makes that work available to every later agent without retraining a model. Reference measurements are informational unless the environment and profile match what the project is evaluating.

Automated discovery of repeated implementations across repositories can propose new patterns. A proposal is not a publication: it still needs contracts, parameters, validation, benchmarks where claimed, qualification and independent acceptance. Deprecated snippets stay available for pinned instances, with their deprecation recorded.

## Open questions

- Which features belong in a lightweight idiom package versus a full snippet package?
- How are cross-language architecture snippets represented when their children target different languages?
- What compatibility rules govern major-version upgrades, especially when evidence depends on a specific verifier?
- How much of a snippet's generator or parameter resolver is runtime code, and how is that code trusted and validated?

## Related documents

- [Architecture model](architecture-model.md)
- [Performance](performance.md)
- [Semantic editing](semantic-editing.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)
- [Specialist](specialist.md)

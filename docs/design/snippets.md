# Snippets

> Choose the smallest reusable part whose contract and checks cover the task.

The [development catalog](../../catalog/rust/README.md) supplies Rust and named tests. Blueprints resolve reusable features and their dependencies. For a standalone component, pass a known ID to `flatcode get` and inspect the returned assumptions before integration.

[Publication](#registry-publication) requires a reviewed package with guarantees and evidence. The design below binds the same names, types and values to the implementation and its required checks.

## At a glance

```mermaid
flowchart TB
    App["Job runner"] --> Store["JobStore"]
    App --> Scheduler["JobScheduler"]
    App --> Queue["JobCommandQueue"]
    App --> Supervisor["WorkerSupervisor"]
    Store --> State["JobLifecycle"]
    Scheduler --> Rule["Eligibility slot"]
    Supervisor --> Worker["Worker"]
```

## Recursive composition

Each node above can be another snippet, an open slot or a bound implementation. A parent checks its children's compatibility and carries its own tests for how they interact. For example, a queue can preserve message order while a worker starts a cancelled job. The [runner](architecture-model.md#the-job-runner) must test that path.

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

Distinguish accepting work from completing it. For example, [serial worker](../../catalog/rust/backend/scheduling/dispatch/serial_worker.rs) submission returns a ticket synchronously. Dequeue ends the cancellation window. Processing happens on the worker thread and shutdown waits for it. The application owns durable identity, progress, results and restart policy.

Publish only supported forms. For one capability with shared meaning, pin named variants within the same immutable package and list their contract differences. Give different capabilities separate IDs. A mismatch needs a separately validated bridge, a new variant or an open slot. Never insert a blocking wait or spawn implicitly.

Rust adapters check trait signatures, lifetimes, `Send` when needed and runtime compatibility. Each variant needs its own checks, including applicable cancellation, blocking and failure paths, and its own required measurements. An equivalence claim defines observable results, errors and effects and needs paired checks or proof at that scope. Speed comparisons need comparable profiles and workloads.

## Granularity

Keep a pure function small. Add state, ports or child slots only when the mechanism needs them. A good split lets a caller change a business rule without replacing the queue, and replace the queue without rewriting the rule. Keep parts together if neither has an independently useful contract.

## How much validation is enough?

Start with what could go wrong. For each guarantee, name its assumptions, scope, failure cases and required executable checks. Every required check must support a guarantee. The author proposes the checks and an independent reviewer challenges gaps. Combine rows when risks overlap. For each failure, ask which check would catch it. Add a check when the answer is unclear.

Every module needs [readable behavior tests](../../catalog/rust/README.md). Choose extra checks per guarantee. For a bounded FIFO queue, test capacity, order and ownership after rejection. Add a benchmark if callers need a throughput target. Add a Verus proof when a precise invariant, such as never exceeding capacity for any sequence of operations, needs to hold beyond the cases exercised. A proof of that invariant says nothing about throughput or ordering.

| Risk | Evidence to require |
| --- | --- |
| Pure operation | Check normal, boundary and specified error cases. For floor division, check both quotient bounds with a positive divisor. Establish positivity separately at each caller. |
| Broad input space or mutable state | Compare against a reference or property. Exercise legal and rejected transitions, sequences and invariants after failures. |
| Shared state, scheduling or unsafe operations | Cover relevant interleavings, capacity, close, cancellation and cleanup. Add applicable memory checks. Record exploration bounds and remaining assumptions. |
| Architecture | Check ownership, ports and dependencies, then exercise real wiring under load, failure and shutdown. Test cross-component guarantees independently of child checks. |

**First package.** We use [floor division](../../src/adapters/languages/rust/pages.rs) to exercise proof, binding and reuse with a small input contract. For `numeric.floor_div`, require a proof of both bounds for unsigned inputs with a positive divisor. For quotient `q`, dividend `n` and divisor `d`, establish `q × d ≤ n < (q + 1) × d` over mathematical integers. A constant zero can satisfy the lower bound alone. Cross-check the emitted function with properties using wider arithmetic to avoid overflow. Include zero items, exact multiples, remainders and maximum inputs. The caller rejects zero page size. Without a compatible prover the required proof is `Unsupported`. When a compatible prover is available but has yet to run, it is `Pending`.

**Stop adding tests** when every promised behavior and credible failure has a check at the right level. Add a case when a plausible bug could pass the current suite. For example, in a disposable copy, change `scheduled_at <= now` to `scheduled_at < now`. The test at the exact due instant should fail.

Use a proof when the contract requires one. Passing samples or bounded exploration supports only the stated coverage. Review the bound code, documentation and executable examples alongside the reusable package. For Rust, apply [the idiom guide](../rust-idioms-and-patterns-review.md) to the implementation, validators and generated output.

Skip timing for a pure helper with no performance promise. A latency, throughput or regression requirement needs a protected workload and threshold at the level of the claim. Measure a queue under contention and a service end to end when those budgets apply. A complexity or allocation bound needs appropriate analysis or instrumentation. See [Performance](performance.md#m1-decisions).

## Validation and execution profiles

Bind tests, examples and applicable benchmarks alongside the implementation. Declare the [required suites and execution capabilities](verification.md#execution-profiles-and-tool-choice). A runner must cover them all, using additional adapters if necessary. A caller selects a supported profile or variant and leaves the protected checks intact.

## Documentation

Ship the [interface documentation and executable examples](documentation.md). Render project purpose, names and units through the same binding. Include required error, panic and safety sections. A missing required section or failing example blocks publication.

## Performance and benchmarks

A package may omit performance claims and benchmarks. A project can still require a [measurement](performance.md) on the bound component. A parent budget needs evidence from the parent workload.

## Discovery and compatibility

Keep one catalog for functions, components and architecture shapes. A [folder](../../catalog/rust/README.md) tells a contributor where to work. The catalog tells an agent what can solve a problem.

### What to index

Build a disposable local index from versioned package manifests, contracts, composition records and evidence at a pinned registry revision. Reindex changed packages and affected parents. Check a clean rebuild against the same queries. Keep the package ID independent of its path and reject duplicate identities for the same release.

| Agent question | Information to retrieve |
| --- | --- |
| What is this for? | Stable ID, version, kind, purpose, capability, aliases, examples and common misuses |
| Will it fit? | Language, framework, input and output types, ports, owner, execution mode, dependencies, resource limits and assumptions |
| What else do I need? | Required children, compatible alternatives, optional features, typed slots and wiring constraints |
| Can I rely on it? | Guarantees, required checks, runner capabilities and current evidence with its scope, workload and environment |

Keep package-specific wording in the manifest. Keep shared synonyms and browsing categories in a separately versioned catalog vocabulary keyed by stable IDs. This lets “large lists” find `virtual_rows` without moving the package or rewriting a published version. Derive compatibility and evidence from their authoritative records. Tags help discovery. Only verified evidence supports a guarantee.

### How an agent searches

The Rust MVP uses one catalog and one ranking implementation. The CLI is the default client. A long-lived client can keep the index open for a pinned revision. An MCP adapter can call that same API if a host needs it. A graph or learned ranker may suggest IDs. Resolve them against the catalog and apply the same filters before offering them.

1. **Find.** Resolve a known ID or a uniquely declared type directly. Otherwise describe one mechanism per query and search names, aliases, purpose and examples. Add semantic ranking only if it improves [measured retrieval](evaluation.md#testing-catalog-search).
2. **Filter.** Reject hard mismatches in types, contracts, dependencies, architecture or execution. Report unknown requirements and missing evidence separately. Never rank a near match as compatible.
3. **Inspect.** Return a short, paged list with exact versions, reasons and gaps. Fetch contracts and evidence on demand. For a shape, expand required children, deduplicate shared dependencies, check their combined constraints and show optional parts separately.
4. **Preview.** Show bindings, open slots and outstanding checks before the architect selects a plan. If nothing fits, identify the blocking constraint or missing capability. Do not silently relax it.

For “fast search”, first distinguish sorted values from free text. Ask about collection size, update rate, memory and latency when they affect the choice. “Fast” belongs in a query. Only [comparable measurements](performance.md#discovery-and-selection) justify a speed ranking.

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

Develop Rust modules and tests in the [catalog](../../catalog/rust/README.md). For publication, give each package its own directory under `registry/rust/`, grouped by capability. For example, use `registry/rust/search/text/prefix/trie_lookup/`. Keep shared components in one place and reference them by stable ID. A move must preserve existing [pins and digests](provenance.md#snippet-provenance-and-the-lockfile).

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

The manifest declares metadata, parameters, contracts and optional performance declarations. Benchmark sources and workloads live in the package, not in ad hoc project scripts. Validation is grouped by the scope it supports; project-level obligations remain part of the project. Registry-stage evidence receipts live under `evidence/registry/` in the package and are covered by its digest; project runs, including reruns at registry stage, live with the project.

## Registry publication

No packages have been published yet. Create the registry directories with the first [batch PR](../workflow.md#snippet-batches). Keep unpublished fixtures outside the registry.

For example, `registry/batches/job-list-001.toml` would submit one package.

```toml
schema = 1
id = "job-list-001"
title = "Full pages in a job list"
summary = "Adds floor division for positive divisors."

[[packages]]
snippet = "numeric.floor_div"
version = "1.0.0"
path = "registry/rust/numeric/floor_div"
```

- Match the lowercase batch ID to the filename stem. List each snippet once with its exact version and a distinct repository-relative path.
- Keep package paths below their language directory. Avoid nested packages, `..` and paths inside `registry/batches/`.
- Include `manifest.toml` and at least one file in each of `implementation/`, `validation/` and `evidence/registry/` at the submitted commit.
- The [PR Gate](../../.github/workflow-policy.json) checks structure. Publication also requires [protected checks, scoped evidence and independent review](../workflow.md#registry-cicd-and-consumer-choice).

## Registry growth

Start with recurring needs in Flatcode itself, such as manifest parsing, dependency traversal and catalog lookup. Check for an existing capability before authoring a new one. Independent agents can draft simple packages in parallel. Reserve stronger reasoning for architecture and ambiguous contracts. Group related packages for [batch review](../workflow.md#snippet-batches), preserving independent review and evidence for each one. The deterministic engine executes its required checks. Reference measurements are informational unless the environment and profile match what the project is evaluating.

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

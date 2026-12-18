# Development lifecycle

> Skeleton-first construction: architecture becomes a compilable, committed baseline before implementation begins.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## At a glance

```mermaid
flowchart TB
    Req["Requirements and architecture"] --> Skeleton["Compilable skeleton and open slots"]
    Skeleton --> Baseline["Baseline validation and commit"]
    Baseline --> Review["Architect review"]
    Review --> Slots["Ready independent slots"]
    Slots --> Impl["Small-model implementation"]
    Impl --> Verified["Incremental validation and verified commits"]
    Verified -.->|Next slots| Slots
```

## Stages

The intended flow for a new system or a substantial change is:

1. **Requirements.** The architect states the system requirements, invariants, acceptance criteria, performance budgets and design constraints.
2. **High-level architecture selection.** The architect selects a high-level architecture snippet, such as a desktop application skeleton, or defines the top-level architecture explicitly.
3. **Recursive decomposition.** The snippet expands into architecture slots; each slot is filled by a child architecture or remains an explicit gap. See [Snippets](snippets.md).
4. **Snippet selection and parameter binding.** Components and mechanisms are bound to snippets, with parameters, types, names, performance profiles and compatibility checked.
5. **Compilable skeleton.** The engine instantiates interfaces, types, ownership, communication, lifecycle management, required baseline tests and, where required, benchmark harnesses and profiles.
6. **Baseline validation.** The skeleton must compile, respect architecture constraints, pass the tests that the high-level snippet provides and, where required, establish its initial performance baseline.
7. **Baseline commit.** The validated skeleton, its architecture and provenance records, transaction claims, lockfile and evidence become a known-good commit with open slots and performance baselines recorded.
8. **Implementation slot scheduling.** The engine derives ready slots from dependencies and, where independent, can schedule several at once.
9. **Small-model implementation.** Each agent receives one bounded slot and fills it; the model writes only the remaining application-specific logic.
10. **Incremental validation and commits.** Each change is verified against its obligations, including any required performance budgets, invalidates only affected evidence and commits as a verified increment.

## The skeleton is a milestone

A skeleton is not empty files or TODO comments. It is a compiling application shape with the following in place:

- interfaces and types at every boundary;
- state ownership and isolation;
- communication paths and their backpressure behavior;
- lifecycle, supervision and shutdown;
- tests that establish the architecture's baseline behavior, such as startup, shutdown, command delivery and nonblocking frontend/backend separation;
- required benchmark harnesses, profiles and initial measurements;
- explicitly registered architecture, implementation and verification slots;
- unimplemented capabilities safely disabled where necessary.

The architect reviews the skeleton before significant inference is spent on implementation. That review is cheaper than reviewing thousands of generated lines later.

## Baseline commit

The baseline commit records source and ID markers, the intended architecture, immutable snippet instances and lockfile, transaction claims, open slots, evidence receipts and performance baselines established so far. The architecture, provenance and evidence records are committed with the source, so a clone can rebuild the query index without the original machine or database; inherited knowledge, conformance and evidence reuse also require the pinned snippet packages, required artifacts and the recorded materialization. Later work happens as transactions against that baseline. A different model, or a human, can resume from the commit and the graph without relying on a previous conversation. The storage model is in [provenance and storage](provenance.md).

The baseline is a starting point, not a claim that the application is complete. Its open slots and disabled capabilities are part of its state.

## Slots and scheduling

An architecture slot is filled by a child architecture. An implementation slot is filled by business logic. A verification slot is filled by missing proof or test evidence. The task graph is derived from their dependencies and contracts, not planned free-form by a model.

A ready slot has all prerequisites satisfied. Independent ready slots can be assigned in parallel, each with its own isolated transaction; see [Semantic editing](semantic-editing.md). A slot that cannot be resolved becomes a missing capability or an escalation, not an invented implementation.

## Completeness gates

The engine distinguishes a skeleton from a finished feature and a finished feature from a release.

- Unimplemented behavior is registered as a slot. It is never represented by a silently wrong default, a dummy value or `todo!` in a production path.
- A completion claim for a component requires the obligations that component declares, including required performance budgets. The shared [validation rules](../../AGENTS.md) apply.
- A release requires no open release-blocking slots, no fresh-evidence gaps for required properties or performance budgets and no disabled capabilities that the release claims to provide.
- Required public documentation is present, its examples pass as required tests and rustdoc builds without the warnings or broken links the repository requires.
- Disabled capabilities are visible to the user and cannot be switched on without the corresponding validated implementation.

These gates are claims about evidence, not about how much code exists.

## After the baseline

Implementation proceeds slot by slot. Each increment runs its required validation and benchmark measurements, commits source, records, lockfile, claims and fresh receipts together, and rebuilds the local index afterward. If a change invalidates a proof, contract, architecture rule or measurement input, only the affected obligations are rechecked; unrelated evidence is retained. Merged trees are validated as new inputs. See [Verification](verification.md), [Performance](performance.md) and [Provenance and storage](provenance.md#transactions-git-and-merges).

## Open questions

Tracked by the M1 scope review in [#1](https://github.com/SharurTrading/flatcode-rs/issues/1); the review classifies each question as an M1 blocker, an M1 follow-up or post-M1.

- Which parts of a skeleton must be generated from a high-level snippet, and which can be created by an architect directly?
- How should an architecture slot be represented while it is unresolved so that tools and humans can inspect it?
- Which gates apply to development branches, merged changes and releases?
- How much of a skeleton's test suite belongs to the snippet versus the project?
- Which performance benchmarks run at skeleton time, and which require a completed implementation to be meaningful?

## Related documents

- [Snippets](snippets.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Documentation and comments](documentation.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)

# Development lifecycle

> Skeleton-first construction: architecture becomes a compilable, committed baseline before implementation begins.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## Stages

The intended flow for a new system or a substantial change is:

1. **Requirements.** The architect states the system requirements, invariants, acceptance criteria, performance budgets and design constraints.
2. **High-level architecture selection.** The architect selects a high-level architecture snippet, such as a desktop application skeleton, or defines the top-level architecture explicitly.
3. **Recursive decomposition.** The snippet expands into architecture slots; each slot is filled by a child architecture or remains an explicit gap. See [Snippets](snippets.md).
4. **Snippet selection and parameter binding.** Components and mechanisms are bound to snippets, with parameters, types, names, performance profiles and compatibility checked.
5. **Compilable skeleton.** The engine instantiates interfaces, types, ownership, communication, lifecycle management, required baseline tests and, where required, benchmark harnesses and profiles.
6. **Baseline validation.** The skeleton must compile, respect architecture constraints, pass the tests that the high-level snippet provides and, where required, establish its initial performance baseline.
7. **Baseline commit.** The validated skeleton and its architecture graph become a known-good commit with open slots and performance baselines recorded.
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

The baseline commit records source, the intended architecture, snippet instances, open slots, evidence and performance baselines established so far. Later work happens as transactions against that baseline. A different model, or a human, can resume from the commit and the graph without relying on a previous conversation.

The baseline is a starting point, not a claim that the application is complete. Its open slots and disabled capabilities are part of its state.

## Slots and scheduling

An architecture slot is filled by a child architecture. An implementation slot is filled by business logic. A verification slot is filled by missing proof or test evidence. The task graph is derived from their dependencies and contracts, not planned free-form by a model.

A ready slot has all prerequisites satisfied. Independent ready slots can be assigned in parallel, each with its own isolated transaction; see [Semantic editing](semantic-editing.md). A slot that cannot be resolved becomes a missing capability or an escalation, not an invented implementation.

## Completeness gates

The engine distinguishes a skeleton from a finished feature and a finished feature from a release.

- Unimplemented behavior is registered as a slot. It is never represented by a silently wrong default, a dummy value or `todo!` in a production path.
- A completion claim for a component requires the obligations that component declares, including required performance budgets. The shared [validation rules](../../AGENTS.md) apply.
- A release requires no open release-blocking slots, no fresh-evidence gaps for required properties or performance budgets and no disabled capabilities that the release claims to provide.
- Disabled capabilities are visible to the user and cannot be switched on without the corresponding validated implementation.

These gates are claims about evidence, not about how much code exists.

## After the baseline

Implementation proceeds slot by slot. Each increment runs its required validation and benchmark measurements, updates evidence and commits. If a change invalidates a proof, contract, architecture rule or measurement input, only the affected obligations are rechecked; unrelated evidence is retained. See [Verification](verification.md) and [Performance](performance.md).

## Open questions

- Which parts of a skeleton must be generated from a high-level snippet, and which can be created by an architect directly?
- How should an architecture slot be represented while it is unresolved so that tools and humans can inspect it?
- Which gates apply to development branches, merged changes and releases?
- How much of a skeleton's test suite belongs to the snippet versus the project?
- Which performance benchmarks run at skeleton time, and which require a completed implementation to be meaningful?

## Related documents

- [Snippets](snippets.md)
- [Performance](performance.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)

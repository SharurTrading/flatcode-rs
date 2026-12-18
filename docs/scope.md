# Scope and M1

> What Flatcode is building, what the first milestone covers, and what "complete" means.

This is the draft scope for the first milestone. [The M1 milestone](https://github.com/SharurTrading/flatcode-rs/milestone/1) tracks it, and [the first M1 issue](https://github.com/SharurTrading/flatcode-rs/issues/1) asks a frontier reviewer at Astra 6.3 or better to finalise this scope, the product goals, the CI/CD process and the small-model experiment ideas. The minimum frontier reviewer is Astra 6.3; later accepted frontier models qualify. The baseline was pushed directly at maintainer direction; direct pushing does not count as approval.

## Product scope

Flatcode is an architecture-first, verification-driven software synthesis engine for small coding models. Its product scope is broader than generation.

| Area | In product scope | Deferred or excluded |
| --- | --- | --- |
| Architecture | Intended and observed architecture, stable identity, ownership, constraints and reconciliation | — |
| Snippets | Versioned snippet packages, recursive composition, typed slots, discovery, validation and upgrades | Snippet library population; the workflow and package model are in scope, not a finished catalogue |
| Construction | Semantic editing, transactions, slots, skeleton-first lifecycle and parallel implementation | Automated construction of a complete production system is later work |
| Assurance | Staged validation, evidence, certification, performance measurement and protected specifications | A complete engine implementation |
| Provenance | Durable Git records, lockfile pins, stable IDs, evidence receipts and a rebuildable query index | A production database service |
| Documentation | Contract-driven API documentation, overlays, comments and executable examples | A hosted documentation site |
| Clients | Typed harness API, CLI, optional specialist and a human view | Native GUI, hosted service and model-provider integrations are deferred clients |
| Shared validation | Registry CI/CD that validates and benchmarks snippets; consumers may trust the published evidence or import the checks and benchmarks they want | Mandatory central validation, a hosted registry service and training a model |
| Repository workflow | Issues, labels, PR format, gates, snippet batches, frontier review and scope control | Company-wide project management |

The repository is at the design and scaffold stage. Listing a capability here does not mean the engine implements it; the [README](../README.md) marks the current status.

## The goals

The product goals are in the [main README](../README.md#what-we-are-trying-to-achieve):

1. Reduce generated output by supplying validated snippets and bindings.
2. Let small models produce frontier-quality work by moving established engineering into the engine and registry.
3. Reduce duplicated consumer validation by making registry validation and benchmark evidence available for reuse.

The third goal is optional for consumers. A project may trust the registry-stage evidence within its recorded scope, or import the validation and benchmark sources it wants and run them itself. Both are valid choices. Registry evidence never discharges instantiation, composition, project-stage or target-environment obligations. Importing tests does not turn them into project-stage evidence or a project-specific guarantee: they remain protected snippet content, and the project owns only their execution and evidence. The rules are in [the registry CI/CD design](design/verification.md#registry-cicd-and-downstream-evidence-reuse).

## M1 scope

M1 completes the architecture, the product scope and the repository workflow, and has them reviewed by a frontier reviewer at Astra 6.3 or better. It does not implement the engine.

In scope:

- Complete and approve the product scope and the three product goals.
- Complete the design set in [docs/design](design/README.md) and resolve or explicitly scope out every open question.
- Establish the repository workflow: mandatory issue labels, issue and pull-request templates, the PR gate, snippet-batch validation, the frontier review record and the issue gate.
- Establish the initial registry CI/CD design, including optional consumer reuse and the snippet batch format.
- Establish the first milestone issue and any follow-up issues, including [branch-protection activation](https://github.com/SharurTrading/flatcode-rs/issues/2).
- Obtain a recorded approval from a frontier reviewer at Astra 6.3 or better for the reviewed commit.

Out of scope for M1:

- Implementing the engine, verifiers, benchmark runners, query index or harness.
- Publishing production snippets or running the registry validation pipeline for real packages.
- Training models or building a GUI.
- Proving product goals with a statistically complete evaluation. Small local-model experiments may inform scope decisions, but M1 does not require a finished evaluation.
- Mandatory central validation or forcing consumers to reuse registry evidence; consumer reuse stays optional.

## Definition of done

M1 is complete when:

- [ ] Every M1 issue is closed, and every follow-up is an issue rather than a note in prose.
- [ ] The product scope, goals, workflow and CICD are finalised with the frontier reviewer.
- [ ] Every design document is reviewed against the laws and has no unresolved in-scope question.
- [ ] The workflow runs from the base revision: labels, issue gate, PR gate, CI and snippet-batch validation.
- [ ] Branch protection enforces the required checks, with the bypass policy recorded.
- [ ] A frontier reviewer at Astra 6.3 or better records `Verdict: Approved` for a named commit, with Law 5 attribution, and the maintainer applies `review:astra-approved`.
- [ ] The approved scope and architecture have no open hidden follow-up; deferred work has issues and a milestone.

"Architecture complete" means every in-scope area has an owning design, every design decision is recorded, every open question has a decision, and out-of-scope work is explicit. It does not mean every idea has been implemented.

## Scope control

- The M1 milestone is the scope boundary. Work outside it is an issue in another milestone, not an unrecorded addition.
- Adding, removing or deferring M1 scope requires a maintainer decision and an updated scope entry; [the first review issue](https://github.com/SharurTrading/flatcode-rs/issues/1) is the record for the initial scope.
- A change to this document, the goals, the workflow or the CICD process follows the workflow itself and needs frontier review when [the workflow](workflow.md#frontier-review) requires it.
- An open question that remains after a change is an issue; the design document links to it. The reviewer checks that no question is left only in fine print.
- A new follow-up created during review is an issue with mandatory labels and a milestone before the reviewed PR is accepted.

## Related documents

- [Documentation hub](README.md)
- [Repository workflow](workflow.md)
- [Design documents](design/README.md)
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md)
- [Repository README](../README.md)
- [AGENTS.md](../AGENTS.md) — repository law

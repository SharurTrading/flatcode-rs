# Scope and M1

> What Flatcode is building, what the first milestone covers, and what "complete" means.

[M1](https://github.com/SharurTrading/flatcode-rs/milestone/1) settles the design and demonstrates the repository workflow. The [baseline review](https://github.com/SharurTrading/flatcode-rs/issues/1) records the verdict for one commit. The repository currently has a CLI scaffold. The mechanisms below are planned.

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

## The goals

Test three claims on the same engineering tasks. Count retries and failed attempts.

1. Reduce model output per independently accepted change.
2. Help a smaller model meet the same correctness, idiom, architecture and readability criteria as a frontier model.
3. Avoid duplicated registry checks when a consumer chooses to trust matching evidence.

A project may instead import selected protected checks and run them. Record the choice per obligation. Missing evidence stays visible. In both cases the project must establish its own bindings, interactions, acceptance and target budgets. See [verification](design/verification.md#registry-cicd-and-downstream-evidence-reuse).

## M1 scope

- Settle the [ten designs](design/README.md), including [shapes and execution modes](https://github.com/SharurTrading/flatcode-rs/issues/5), and define the registry publication and consumer paths.
- Check issue metadata and frontier records on GitHub. Test the [workflow](workflow.md), including snippet batch structure and policy rejection cases, locally.
- Agree on the [local-model comparison](design/evaluation.md#first-measurable-slice). Execution belongs to the [post-M1 Rust direction](https://github.com/SharurTrading/flatcode-rs/issues/4).

M1 excludes implementing the engine, harness, index, verifiers or benchmark runners, publishing snippets, training models and building a GUI. No package count or model result gates M1.

## Definition of done

- [ ] Each design question has a decision in its owning document. Every remaining follow-up has a labeled issue and milestone.
- [ ] The exact baseline passes `./check` locally, including documentation, workflow tests, Rust formatting, Clippy, tests and rustdoc.
- [ ] A frontier reviewer at Astra 6.3 or better approves the final baseline commit containing the designs and workflow. The maintainer verifies the record on [#1](https://github.com/SharurTrading/flatcode-rs/issues/1) and applies `review:astra-approved`.
- [ ] All M1 issues are closed. Close the baseline issue last.

## Scope control

The maintainer records scope changes in an issue and keeps this page in sync. The [decision on #1](https://github.com/SharurTrading/flatcode-rs/issues/1#issuecomment-7835669614) allows [direct pushes through MVP](workflow.md#direct-pushes-through-mvp). [Hosted enforcement and branch protection](https://github.com/SharurTrading/flatcode-rs/issues/2) follow the MVP. The [handoff](https://github.com/SharurTrading/flatcode-rs/issues/6) coordinates review under [Law 7](../AGENTS.md#law-7--issue-and-review-workflow-wf-github).

## Related documents

- [Documentation hub](README.md)
- [Repository workflow](workflow.md)
- [Design documents](design/README.md)
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md)
- [Repository README](../README.md)
- [AGENTS.md](../AGENTS.md) — repository law

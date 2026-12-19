# Semantic editing and transactions

> How agents change software through semantic operations, and how the engine applies, verifies and commits those changes atomically.

The [first insertion](../scope.md#first-working-change) needs one reliable transaction. Start with a known package and a named target. Keep automatic discovery and parallel edits off that path.

## At a glance

```mermaid
flowchart TB
    Plan["Plan change"] --> Check{"Architecture checks?"}
    Check -->|No| Reject["Reject"]
    Check -->|Yes| Apply["Apply in isolation"]
    Apply --> Validate{"Validation passes?"}
    Validate -->|No| Rollback["Roll back"]
    Validate -->|Yes| Commit["Commit transaction"]
```

## Why semantic operations

The caller describes the intended result. The engine resolves symbols, names and ownership, previews the effect and controls validation. These operation names illustrate the typed API.

| Operation family | Examples | Purpose |
| --- | --- | --- |
| Snippet | `snippet.search`, `snippet.inspect`, `snippet.instantiate`, `snippet.replace` | Find and apply reusable implementations |
| Architecture | `architecture.inspect`, `architecture.connect`, `architecture.move` | Query and change the intended structure |
| Symbol | `symbol.rename`, `symbol.bind`, `symbol.inspect` | Change language-level entities or bindings |
| Slot | `slot.resolve`, `slot.decompose` | Fill or split an open piece of work |
| Verification | `verification.run` | Establish evidence for obligations |
| Performance | `benchmark.run`, `benchmark.compare` | Measure candidates and evaluate performance requirements |
| Transaction | `transaction.commit` | Apply the validated set of changes |

An agent does not need to emit code to rename a symbol, instantiate a known implementation or connect two components. Those operations are resolved deterministically from the requested result.

## Example

For the job list, request the number of **full** pages. This illustrates the change to preview, with the exact package supplied by the project lock.

```yaml
operation: snippet.instantiate
snippet: numeric.floor_div
target: job_list.full_pages_for_items
bindings:
  dividend: item_count
  divisor: page_size
  quotient: pages
```

Resolve the full pin, the target and its owner. Show the caller the changed interface, bound example, affected files and checks, including the positive page size obligation. Stop on a missing pin or name collision. Apply only the approved plan.

For the first integration test, run the same request twice against identical starting inputs. Compare generated output and bindings, accounting for separately allocated IDs. Next, supply a candidate that fails a required check. In a separate trial, advance the base during validation. Both attempts must leave the accepted branch untouched by the transaction.

## What the pilot API returns

Use [catalog search](../../src/application/catalog/mod.rs) for discovery and inspect the exact pin before assembly. Run `flatcode-dev brief PACKAGE` to get a short parameter contract with an unrelated worked example. Keep source, validators and selection policy outside the model response. The [local transactions](../../src/application/transactions/project.rs) cover new projects and replay. In-place edits are a later step.

| Request | What the caller gets |
| --- | --- |
| Inspect a package at an exact pin | Purpose, assumptions, guarantees, supported variants and the checks for each guarantee. Identify missing or stale evidence. |
| Search for a target slot | Compatible pins and variants, the reasons they fit, missing decisions and any unmet requirements. Show required children separately from options. |
| Preview a binding or slot fill | Base revision, chosen pins, source of each constraint, public names, bound examples, affected files, open slots and checks to renew. |
| Verify the approved preview | Results by guarantee and stage, including scope, failures and required checks that could not run. |
| Commit a verified change | Commit and receipt references for the validated snapshot, or a reason the engine left the accepted project unchanged. |

### Choosing an execution variant

For example, an agent could ask for a sender by naming the target slot. This request is illustrative.

```yaml
operation: snippet.search
target: job_runner.scheduler.command_sender
```

Combine the applicable project, [shape](architecture-model.md#architecture-shapes) and port requirements. Keep the source of each one. A local preference can rank compatible candidates. If two requirements conflict, show both sources and stop selection. If the [completion mode](snippets.md#synchronous-and-asynchronous-apis) is undecided, ask the architect even when only one variant exists.

Suppose the scheduler requires asynchronous delivery to a bounded queue without blocking the calling thread. These three candidates illustrate why the engine checks each requirement separately.

| Sender | Result |
| --- | --- |
| Returns immediately with a queue-full error | Reject. Completion is synchronous even though the thread never waits. |
| Waits on the calling thread for space | Reject. Completion is synchronous and the wait blocks the thread. |
| Awaits space without blocking the thread | Passes these two checks. Still check capacity, ordering, cancellation, shutdown, runtime and evidence. |

Report missing evidence as a verification gap. Never start a task or insert a blocking wait implicitly. Check the selected variant again when binding it, even if the caller supplied its ID directly.

## Semantic locations

A location may be expressed by file and line for convenience, but the engine resolves it to an architectural entity, a symbol or a supported anchor before applying a change. Raw line numbers are not durable.

Changes are applied through the language adapter using an AST. Formatting and comments are preserved or normalized according to the planned operation. An operation that cannot identify a stable target must fail rather than guess.

## Documentation and comments

Doc comments are attached to entities and travel with them through semantic operations. The engine re-renders generated documentation when a contract, binding, overlay or template changes and updates binding-aware references and intra-doc links. Local implementation comments are preserved by AST edits, but they belong to the implementation and may be replaced when that implementation is replaced. Project-specific narrative that must survive replacement belongs in a documentation overlay.

A transaction cannot remove or weaken required documentation sections or contract-derived facts. Documentation examples are validation, so changing or deleting one invalidates its evidence. Prose edits that change a claimed guarantee require the corresponding contract change. Implementation agents may propose documentation improvements and candidate examples; protected public documentation is part of the interface. See [documentation and comments](documentation.md).

## Transactions

A change is a transaction over architecture, source, provenance and evidence.

1. **Plan.** Resolve the target entities, snippets and parameters; derive the expected architectural and validation effects.
2. **Check.** Reject prohibited dependencies, ownership violations and incompatible interfaces before editing.
3. **Apply.** Perform the semantic edits in an isolated working state.
4. **Validate.** Run the obligations required by the transaction's claim, including required benchmark acceptance where a performance budget applies, against the exact materialized execution snapshot for the change.
5. **Commit or roll back.** Commit source, markers, architecture and provenance records, lockfile, claim record and fresh evidence as one Git commit, or discard the working state.

The transaction records a claim, such as "fill this slot" or "complete this component", as an immutable record under `.flatcode/transactions/` naming its targets, obligation stages, receipt digests, authority references and result. Only the obligations required by that claim become mandatory for the commit. [Law 2](../../AGENTS.md) defines the evidence and claim rules.

The commit reproduces the validated snapshot under the recorded Git materialization; evidence for inputs that were not committed is local until re-established. The local query index is updated after the commit and is not part of the atomic boundary; deleting it does not erase claim records. Git merges files rather than transactions, so a merged tree is a new input that must be revalidated; evidence from either branch is current only if its input manifest still matches. Evidence established later by an attested CI execution of the deterministic engine or a target-hardware measurement is appended as an evidence-only record and claim or acceptance record referencing the validated snapshot. The commit, merge and authority rules are in [provenance and storage](provenance.md#transactions-git-and-merges).

A human editing source outside the engine is handled as reconciliation, not as a transaction that bypassed the engine's checks. See the [architecture model](architecture-model.md).

## Novel code

Application-specific logic that no snippet covers enters through an implementation slot. The model may write that code, along with exploratory tests and formal proofs against protected specifications. The engine controls imports, scopes, formatting, provenance and certification; candidate evidence is accepted only through the validation rules. This is the only routine path that generates source directly.

Performance requirements are protected specification in the same way. The implementation agent may propose optimizations and additional benchmarks; it may not weaken a required budget, change the benchmark profile or alter the acceptance policy used to establish it. A required benchmark measurement is part of the transaction's validation, and a failed budget blocks the commit. See [Performance](performance.md).

## Parallel agents

Independent slots can be implemented concurrently. The engine derives independence from the architecture and task dependency graphs, not from file names.

- Each agent receives one slot, its bounded context package, and an isolated transaction.
- The engine records which entities each transaction may modify and detects overlapping changes.
- When transactions finish, the engine merges them, rechecks architecture and validates the merged result. A conflict invalidates affected evidence rather than being silently resolved, and a merged tree is validated as a new input.
- An agent never receives write access to an entity outside its assigned transaction.

This lets several small models implement independent parts of an application while the engine owns coordination and conflict detection.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Resolution | Use syntax for local edits with a stable target. Resolve references, imports, moves, renames, types, visibility and expansions through semantic tooling. Stop on uncertainty and validate the result. |
| Q2 · Isolation | Preview changes in memory. Validate each transaction in its own worktree and commit only the validated snapshot if its base still matches. |
| Q3 · Conflicts | Combine identical records or demonstrably independent changes and revalidate. Escalate overlapping writes, changed prerequisites, uncertain identity and protected edits. |
| Q4 · Authority | Implementers inspect, submit assigned fills and candidate checks, and request runs. Authorized architects decide boundaries and ownership. Specification, validator and policy changes require the snippet author or recorded human approval. |

## Related documents

- [Architecture model](architecture-model.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Snippets](snippets.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)

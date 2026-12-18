# Semantic editing and transactions

> How agents change software through semantic operations, and how the engine applies, verifies and commits those changes atomically.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## At a glance

```mermaid
flowchart LR
    Plan["Plan change"] --> Check{"Architecture checks?"}
    Check -->|No| Reject["Reject"]
    Check -->|Yes| Apply["Apply in isolation"]
    Apply --> Validate{"Validation passes?"}
    Validate -->|No| Rollback["Roll back"]
    Validate -->|Yes| Commit["Commit transaction"]
```

## Why semantic operations

A text patch is not a safe unit of engineering change. It can break imports, names and ownership, bypass architectural constraints, and leave validation attached to code that has changed. It also forces a model to generate source text for operations the engine already understands.

Flatcode exposes operations over entities, snippets, architecture and slots. The model decides what should change; the engine performs the change through the language adapter.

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

The following is illustrative. A request to instantiate a sorted-lookup snippet into an order-book function binds names and target symbols, not lines of code:

```yaml
operation: snippet.instantiate
snippet: collections.binary_search
target: market_data.orderbook.find_price
bindings:
  collection: price_levels
  target: requested_price
  result: price_level_index
```

The engine resolves the target entity, checks the snippet's preconditions and architecture compatibility, binds imports and names, applies the AST change, formats the result, instantiates the validators and records provenance. The caller approves or rejects a structured plan; it does not edit the resulting source by hand.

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

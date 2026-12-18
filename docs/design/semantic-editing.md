# Semantic editing and transactions

> How agents change software through semantic operations, and how the engine applies, verifies and commits those changes atomically.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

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

## Transactions

A change is a transaction over architecture, source and evidence.

1. **Plan.** Resolve the target entities, snippets and parameters; derive the expected architectural and validation effects.
2. **Check.** Reject prohibited dependencies, ownership violations and incompatible interfaces before editing.
3. **Apply.** Perform the semantic edits in an isolated working state.
4. **Validate.** Run the obligations required by the transaction's claim, including required benchmark acceptance where a performance budget applies.
5. **Commit or roll back.** Commit architecture, source, provenance and fresh evidence together, or discard the working state.

The transaction records a claim, such as "fill this slot" or "complete this component". Only the obligations required by that claim become mandatory for the commit. [Law 2](../../AGENTS.md) defines the evidence and claim rules.

A human editing source outside the engine is handled as reconciliation, not as a transaction that bypassed the engine's checks. See the [architecture model](architecture-model.md).

## Novel code

Application-specific logic that no snippet covers enters through an implementation slot. The model may write that code, along with exploratory tests and formal proofs against protected specifications. The engine controls imports, scopes, formatting, provenance and certification; candidate evidence is accepted only through the validation rules. This is the only routine path that generates source directly.

Performance requirements are protected specification in the same way. The implementation agent may propose optimizations and additional benchmarks; it may not weaken a required budget, change the benchmark profile or alter the acceptance policy used to establish it. A required benchmark measurement is part of the transaction's validation, and a failed budget blocks the commit. See [Performance](performance.md).

## Parallel agents

Independent slots can be implemented concurrently. The engine derives independence from the architecture and task dependency graphs, not from file names.

- Each agent receives one slot, its bounded context package, and an isolated transaction.
- The engine records which entities each transaction may modify and detects overlapping changes.
- When transactions finish, the engine merges them, rechecks architecture and validates the merged result. A conflict invalidates both transactions' affected evidence rather than being silently resolved.
- An agent never receives write access to an entity outside its assigned transaction.

This lets several small models implement independent parts of an application while the engine owns coordination and conflict detection.

## Open questions

- Which changes can operate directly on an in-memory AST, and which require a compiler or language-server round trip?
- How should transactions be isolated for large repositories: worktrees, in-memory overlays or both?
- How does the engine choose between automatic conflict resolution and returning the conflict to the architect?
- Which operations are exposed to implementation agents, and which require an architect or human approver?

## Related documents

- [Architecture model](architecture-model.md)
- [Performance](performance.md)
- [Snippets](snippets.md)
- [Development lifecycle](development-lifecycle.md)
- [Verification](verification.md)

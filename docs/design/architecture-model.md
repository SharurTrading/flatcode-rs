# Architecture model

> How Flatcode records intended architecture, gives meaningful entities identity and ownership, enforces constraints, and reconciles design with real source.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## Two views of the software

Flatcode keeps two representations that answer different questions.

| View | Built from | Authority |
| --- | --- | --- |
| Intended architecture | Requirements, components, interfaces, ownership, constraints and decisions authored or approved by humans and architects | What the project means to be |
| Observed architecture | Compiler and language analysis of current source, tests and dependencies | What the source currently contains |
| Reconciliation | Deterministic comparison of the two | Detects drift; never rewrites intent silently |

The intended architecture is the design. The observed architecture is evidence about the implementation. Neither replaces the other: a human may edit Rust directly and still be right, and a passing build does not make an unauthorized dependency acceptable.

Requirements attach to architecture nodes and carry the evidence classes needed to establish them, including functional, architectural and performance requirements. An architecture node does not prove a requirement by being present in the graph.

## Identity and ownership

Every meaningful source-level entity has a stable identity and exactly one architectural owner. This covers modules, functions, structs, enums, traits, trait implementations, constants, static items and important state objects. Local variables, expressions and temporary values are ephemeral and stay inside their containing entity.

The owner is the lowest architecture node responsible for the entity. An entity may participate in relationships with many other nodes; it still has one owner.

| Identity | Purpose | Stability |
| --- | --- | --- |
| Stable entity ID | Permanent reference used by contracts, evidence, requirements and transactions | Survives renames, file moves and implementation replacement |
| Architectural address | Human-readable location such as `execution.risk_engine.functions.validate_order` | May change when the design changes |
| Language symbol path | Language-level name such as `crate::risk::validate_order` | Changes on rename or module move |
| Source location | File and span in the current checkout | Ephemeral; never a durable reference |
| Snippet instance ID | Provenance for a managed implementation | Changes when a new instance or version is adopted |

Stable IDs are opaque. They are never derived from a name, path or line number. A function that moves to another file is still the same entity; replacing its implementation through a new snippet version updates provenance while preserving the entity ID when the architectural role is unchanged.

For semantic operations, the engine carries identity through the change. For out-of-band edits, it reindexes the source and attempts deterministic re-identification. When names, paths and signatures cannot identify an entity unambiguously, the result is drift for a human or architect to reconcile, not a silently reassigned ID.

A stable entity record might look like this, with illustrative names:

```yaml
entity:
  id: fn_01842
  name: calculate_position_size
  owner: execution.risk_engine
  source: crates/rms/src/sizing.rs
  provenance:
    snippet: arithmetic.bounded_division
    version: 1.2.0
  contracts:
    - maximum_risk_not_exceeded
  relationships:
    called_by:
      - validate_order
```

## Hierarchy and graph

Ownership forms a hierarchy. Relationships form a graph over the same entities. The hierarchy answers "who owns this"; the graph answers "what does it touch".

| Relationship | Meaning |
| --- | --- |
| contains | Architectural ownership |
| depends_on | A component or module requires another |
| calls, implements | Function invocation and trait implementation |
| reads, writes | State access and mutation |
| requires, guarantees | Contracts and their obligations |
| instantiated_from, verified_by | Snippet provenance and evidence |

Relationships can cross ownership boundaries; that is why they are separate from the hierarchy. An edge that crosses a boundary marked as forbidden is an architecture violation.

## Architecture is an enforced contract

Constraints are executable rules, not documentation. Examples from the trading engine:

- The GUI cannot depend on the broker gateway.
- Every order must pass through the risk engine.
- The account ledger exclusively owns `AccountState`.
- Market data cannot mutate account state.
- The domain cannot depend on infrastructure.
- The copy trader cannot bypass account risk.
- The risk engine must not allocate per order and must meet its p99 latency budget.

The engine evaluates a proposed change before applying it. A prohibited dependency, ownership violation or incompatible interface is rejected. A deliberate architecture change needs the appropriate human or architect approval and becomes an architecture transaction of its own.

Not every rule is a graph check. Structural constraints are checked on dependencies, ownership and interfaces. Behavioral constraints, such as "no order reaches a broker without risk approval", become proof, test or runtime obligations with their own evidence. Performance requirements become benchmark obligations scoped to a declared environment and workload. The engine must state which kind of enforcement a rule has instead of implying graph inspection proves behavior. See [Performance](performance.md).

## Intended, observed and reconciliation

Source changes arrive from human IDEs, conventional coding agents, snippets, code generation and Git merges. After any source or dependency change, the engine reindexes and compares observed architecture with intent.

Drift is reported with its expected owner and required action. Examples:

| Drift | Example | Required response |
| --- | --- | --- |
| New entity | A function added in an IDE | Assign an owner and prove it belongs to the intended design |
| Removed entity | A required function deleted | Restore it or obtain an approved architecture change |
| Changed interface | A public signature changed | Update contracts and revalidate evidence |
| New dependency or ownership violation | GUI imports the gateway | Reject, or approve an architecture change |
| Managed implementation changed | A generated snippet body was edited directly | Invalidate provenance and evidence; repair or detach |
| Stale evidence | A contract or dependency changed | Revalidate the affected obligations |

Reconciliation never silently rewrites the intended architecture to match the source. It produces a diff, labels violations, invalidates affected evidence and offers transactions: adopt the observed change, restore the intended design, or supersede the design. Those transactions follow [semantic editing](semantic-editing.md) and are subject to validation.

A conventional agent that edits source directly is allowed to do so, but it becomes an external change: the engine may adopt it, reject it or require reconciliation. Direct editing is not a way around architecture rules.

## The human view

The GUI is deferred, but its requirements shape the model now. The human and the agents must be able to query the same graph, at different levels of detail.

| Zoom level | What the reader sees |
| --- | --- |
| System | Major systems and responsibilities |
| Subsystem | Component boundaries and dependencies |
| Component | Interfaces, owned state and requirements |
| Object | Types, ownership and relationships |
| Function | Implementation, contracts and provenance |
| Verification | Evidence, assumptions and outstanding obligations |

Useful views include the architecture hierarchy, dependency and call graphs, data flow, implementation progress, architectural diffs and verification coverage. These are queries over the model, not separate documents that must be kept in sync.

## Open questions

- How are out-of-band renames and moves matched without embedding intrusive markers in source?
- Which constraints can be represented declaratively, and which need a proof or a runtime check?
- How much historical identity and architecture state must survive destructive refactors?
- Which parts of the model need to be stored as text in the repository rather than only in an index?

## Related documents

- [Snippets](snippets.md)
- [Performance](performance.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)

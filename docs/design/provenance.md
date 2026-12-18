# Provenance and storage

> How Flatcode keeps architecture, identity and snippet provenance in the repository and projects them into a rebuildable local index.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

The architecture graph must outlive the process, machine and model that built it. Flatcode therefore commits the graph's declared state with the source code and treats its query database as a disposable projection. This document owns that storage model, the link from source to stable identity, snippet pinning and the guarantees of the query index. [Architecture model](architecture-model.md) owns identity and reconciliation semantics, [Snippets](snippets.md) owns versions and upgrades, [Verification](verification.md) owns evidence and certification, and [Semantic editing](semantic-editing.md) owns transactions.

## At a glance

```mermaid
flowchart LR
    subgraph Durable["Committed to Git"]
        Records["Project records, lockfile and evidence receipts"]
        Source["Source and ID markers"]
    end
    Records --> Index["Rebuildable local index"]
    Source --> Index
    Index --> API["Query API"]
    API --> Actors["Architect, humans and agents"]
    Actors -.->|Validated transactions| Records
    Actors -.->|Validated edits| Source
```

## Storage layers

| Storage | Contents | Authority | Committed to Git |
| --- | --- | --- | --- |
| Project records in `.flatcode/` | Architecture, entity and instance records, requirements, contracts, decisions, transaction claims, slots, evidence receipts and the snippet lockfile | Canonical intent and provenance | Yes |
| Source code and ID markers | Executable implementation and stable identity markers | Canonical implementation; observed facts are derived from it | Yes |
| Snippet registry | Published snippet packages, validation and benchmarks | Immutable for a version; pinned by the lockfile | Separate versioned registry |
| Local index | Combined graph projection and verification cache | Derived; never authoritative | No |
| Verification artifacts | Raw logs, traces, proof and measurement outputs | Supporting artifacts referenced by evidence receipts | Per project retention policy |

Git is the durable project record. `index.sqlite` is a local cache of queries, observed facts and validation work; it can be deleted at any time and rebuilt from committed records, source and the pinned snippet packages. Cloning the repository restores the architecture and provenance without the original machine or database. Regenerating code or running shipped validators additionally requires the pinned snippet packages, which may live in a separate registry.

Knowledge is kept in distinct categories because each has a different owner and failure mode.

| Knowledge | Examples | Home |
| --- | --- | --- |
| Declared intent | Purpose, ownership, requirements, project contracts, constraints and architecture | Committed project records, changed by approved semantic transactions |
| Authority decisions | Approved architecture or protected-specification changes, validator changes and detach decisions | Committed decision and approval records; never inferred from source or evidence |
| Recovery hints | Last-known item kind, file, symbol, signature and parent for an entity | Committed only to re-associate identity; never a current observation or authority |
| Inherited knowledge | Snippet guarantees, parameters, validators, benchmarks, complexity claims and registry-stage evidence receipts | Snippet package and registry record, pinned by the lockfile and referenced rather than copied |
| Evidence receipts | Results produced for an obligation under a protected policy, with inputs, scope, coverage, environment and artifact references | Committed or package-pinned receipts; valid only for their recorded inputs, stage and acceptance |
| Transaction claims | Claim, targets, obligation stages, receipt digests, authority references and result | Committed transaction records; audit of what was claimed and justified |
| Observed facts | Symbols, signatures, call and data-flow edges, source mappings and current implementation digests | Language adapter and local index, rebuilt from source |
| Derived state | Management labels, evidence freshness, certification and query answers | Computed from the records above |

Recovery hints are the one exception to keeping observed facts out of metadata: they are committed solely so identity can be recovered when a local index is gone or a marker is missing, and they are never read as the current location or signature. Current locations and signatures are always re-extracted.

A project record that copied inherited contracts or observed call edges would have to be maintained twice and could contradict the pinned snippet or the source. The index materializes them for fast queries; the materialization is never authoritative. Reconciliation is the only route by which observed facts can change declared records, and an approval or evidence receipt is not a substitute for the other: a decision can authorize a specification change, but only fresh evidence establishes the resulting guarantee.

## Repository layout

A project keeps its durable state beside its code. The layout is illustrative; the query API does not expose it as a format.

```text
my-project/
├── .flatcode/
│   ├── project.toml
│   ├── architecture/
│   ├── entities/
│   ├── instances/
│   ├── requirements/
│   ├── contracts/
│   ├── decisions/
│   ├── transactions/
│   ├── slots/
│   ├── evidence/
│   ├── snippets.lock
│   └── cache/
│       └── index.sqlite
├── crates/
├── Cargo.toml
└── .gitignore
```

| Path | Holds |
| --- | --- |
| `.flatcode/project.toml` | Project identity, record format version, registry source and project policies such as required snippet versions, evidence trust and artifact retention |
| `.flatcode/architecture/` | Intended architecture: components, interfaces, ownership, constraints and relationships |
| `.flatcode/entities/` | Stable entity identities, owners, purposes, application contracts and source-binding hints |
| `.flatcode/instances/` | Immutable snippet instance records, bindings, generation manifests, predecessor links and slot-fill bindings |
| `.flatcode/requirements/`, `.flatcode/contracts/`, `.flatcode/decisions/`, `.flatcode/slots/` | Requirements and their links, project-level contracts, architectural decisions and approvals, and unresolved work |
| `.flatcode/transactions/` | Immutable claim records: target entities and obligations, stages, receipt digests, authority references and result |
| `.flatcode/evidence/` | Project-held receipts for each stage, protected evidence policy and acceptance decisions, and references to retained artifacts |
| `.flatcode/snippets.lock` | Exact snippet packages and digests for active instances, including the transitive composition closure |
| `.flatcode/cache/` | Local index and verification cache; ignored by Git |

Records are grouped for review and merge; placing one file per entity would create an excessive number of small conflicts. `.flatcode/cache/` is ignored. Large artifacts may be excluded or stored through Git LFS or a content-addressed store, but the evidence receipt remains committed and names what it references. The initial serialization uses TOML with an explicit schema version; the format belongs to an adapter, not to the core model.

## Identity and implementation

Identity and implementation content are recorded separately. Examples abbreviate opaque IDs such as `fn_01842`. Stored records and markers use full UUIDs.

| Value | Meaning | Stability |
| --- | --- | --- |
| Stable entity ID | The architectural role and its purpose | Survives renames, file moves and implementation replacement |
| Snippet ID and version | The published reusable package | Immutable; changes on upgrade or replacement |
| Snippet instance ID | A concrete instantiation of a package with bindings | New on instantiation, reconfiguration, upgrade, replacement or slot fill |
| Source binding | Last-known item kind, file, symbol, signature and parent entity | Committed recovery hint; reconciled; never the current location or identity |
| Generation manifest | Language adapter, generator and formatter identities and digests, canonicalization version and expansion inputs | Recorded in the instance and pinned by digest in the lock; conformance requires a matching manifest |
| Generation digest | Canonical form of the generated region at instantiation | Recorded provenance and comparison baseline |
| Implementation digest | Canonical form of the region in the current source | Derived; changes when the implementation changes |
| Evidence ID | A scoped validation result for an obligation | Tied to its inputs; stale when a relevant input changes |

IDs are opaque and are generated so that independently created branches do not share a predictable sequence. A collision is detected and resolved as a conflict that requires an explicit decision. Retired IDs are tombstoned and never reused after deletion; detaching an entity does not retire its ID. The source binding is committed so recovery does not depend on a local index.

Replacing `collections.search.binary@1.3.0` with a different algorithm or version creates a new instance and updates the instance reference, generation digest and evidence. The entity ID remains while the architectural role and owner are unchanged and the interface change is compatible or approved. Splitting one entity, merging entities or changing the role is an identity decision: the engine records which IDs continue, retires the others and never reuses them. The basis for a recovered or moved identity is recorded with the decision, and an ambiguous match requires confirmation.

Project-level entity IDs are assigned to architectural entities and to entities that carry a project contract, requirement or ownership decision. Helpers internal to a generated snippet instance may be addressed through the instance and the snippet's own symbol identity; promoting one to a project entity is an explicit change. This keeps helper churn during an upgrade from minting and retiring project identities.

The engine compares the observed implementation digest with the generation digest to detect divergence without asking a model to infer what the code is. The language adapter defines the canonical form. Formatting and ID marker comments do not affect it. Required documentation and behavior-bearing content do, including executable documentation examples and code generated by macros. A formatting-only change is not divergence; a changed expression, bound constant, protected validator or required documentation section is.

The instance record holds a generation manifest: the adapter, generator and formatter identities and digests, canonicalization version, and the expansion and documentation-example inputs that determine the expected output. The lock entry pins its digest and the expected output digest. Conformance is compared only under a matching manifest. If the pinned package or generator is unavailable, conformance is unknown rather than conforming or diverged. A change in generated output caused by a toolchain, dependency, adapter or formatter change under that same source is reported as tooling or evidence staleness, not as a source edit.

## Source markers

The Rust source carries a minimal marker for an entity:

```rust
// flatcode:id=fn_01842
pub fn find_price_level(
    price_levels: &[PriceLevel],
    requested_price: Price,
) -> Option<usize> {
    // Generated implementation
}
```

The marker carries only the entity ID. Purpose, ownership, provenance, bindings, contracts and evidence remain in the committed records. It is an identity anchor, not documentation: it carries no snippet, generation or review notice, and it does not replace the public documentation or local comments described in [Documentation and comments](documentation.md). Rust marker syntax and its placement rules belong to the Rust adapter: the marker is leading trivia attached to the next item declaration, so attributes and doc comments remain with that item; it is not a line-based scan. Another language defines its own marker, and the core only requires a language-level way to associate an anchor with an entity.

Semantic operations carry the marker and update the committed binding hint together. Reconcile moves against the committed role and owner. A missing expected marker is drift. Apply the [recovery rule](architecture-model.md#m1-decisions) and restore the marker only through a recorded transaction.

A marker alone never creates, adopts or reassigns an identity. The engine checks markers against the committed identities and the item they annotate. A duplicate ID, a marker that conflicts with a known binding, a marker for an unknown entity or a marker on the wrong kind of item becomes a conflict. It never silently reassigns an ID, and the marker does not outrank the canonical identity record. While an identity is unresolved, evidence attributed through it cannot be current; evidence that depends on it waits for resolution.

A marker is not required for handwritten code to have an identity. The engine adds markers to project-level entities it creates or adopts; instance-internal helpers are addressed through the instance and the snippet's own symbols. Reconciliation can assign identity to a previously unknown item only through an accepted change; it does not invent stable IDs for arbitrary new code. Some generated constructs, such as expansions that cannot carry a reliable marker, use generation provenance and the instance binding instead; if neither identifies them, the engine reports the limitation. Details of matching and drift handling are in [the architecture model](architecture-model.md#intended-observed-and-reconciliation).

## Snippet provenance and the lockfile

An illustrative instance record:

```toml
[entity]
id = "fn_01842"
owner = "market_data.orderbook"
purpose = "Locate a price level in the order book"

[source_binding]
file = "crates/orderbook/src/index.rs"
symbol = "orderbook::index::find_price_level"

[instance]
id = "inst_00912"
snippet = "collections.search.binary"
version = "1.3.0"

[bindings]
collection = "price_levels"
target = "requested_price"
element_type = "PriceLevel"
```

The record references the snippet; it does not copy the snippet's guarantees, complexity, validators or benchmarks. Those are inherited knowledge from the pinned package and are materialized by the index for queries. Project-specific obligations are recorded as project contracts or requirements linked to the entity. The implementation mode and management labels are derived, not stored as an approval.

Instance records are immutable. Instantiate creates one record. An upgrade, replacement, reconfiguration or slot fill creates a new instance record with a `replaces` link to its predecessor; a slot fill is a new parent instance and also links the separately identified child or custom entity it introduces. The entity keeps its ID and points at the current instance, and the lock entry for the new instance records the updated slot-fill digest and child pins. Superseded records and lock entries remain so lineage and old evidence stay attributable without reconstructing history from Git. A detach decision changes the entity's binding and records its authority, but does not mutate the instance record. Evidence established for an old instance remains historical and is never current for its replacement.

`.flatcode/snippets.lock` is the resolved provenance snapshot for active instances. Each entry records the instance and entity-ID bindings, snippet ID and exact version, immutable registry locator and revision, whole-package digest, canonical binding and slot-fill digest, generation manifest digest and expected output digest, selected validation and benchmark variants, registry attestation where one exists, and resolved child instances with their pins. The package digest covers every file in the evidence-bearing package: implementation, required documentation including examples, contracts, parameter schema, validators, checks, benchmarks, workloads, performance declarations, required test categories and runner capabilities, slots, any generator, and registry-stage evidence receipts. An implementation-only hash is insufficient, because a changed validator, benchmark, contract, documentation example or binding changes what evidence establishes while leaving the implementation bytes unchanged. A documentation or example change is therefore a package change and invalidates its dependent evidence. A mutable branch or tag is not a pin. The resolved closure and protected digests are validated before an instance is accepted.

The lockfile is engine-generated and changed only by an explicit instance operation; indexing and merges never refresh it to the latest version. Historical instance and evidence receipts retain the version and digest under which they were established after an active pin is dropped. Dependency locks, toolchain and execution profiles are separate evidence inputs, recorded by digest in receipts rather than copied into the snippet pin.

A newer version of a snippet does not move a pin or alter existing evidence. Adopting it is an upgrade transaction that creates a new instance and lock entry and updates the entity and evidence together; see [versions and upgrades](snippets.md#versions-and-upgrades). Detached entities keep their provenance history but no longer require an active pin or receive automatic upgrades; current inherited guarantees and evidence end, and project-stage evidence is required.

### Management labels and freshness

The labels below describe different questions, not one enumeration. `managed`, `detached` and `local` are lifecycle bindings: a managed entity is an active snippet instance, a detached entity is an explicit decision to own snippet-derived code locally, and a local entity has no snippet binding. `reconfigured` and `extended` are operations, not states; they create a new instance or composition with lineage. `diverged` is a derived integrity finding, and `stale` is evidence freshness owned by [Verification](verification.md#result-states). The query API reports these dimensions separately, and none is a writable approval field.

| Label | Kind | Meaning | Effect |
| --- | --- | --- | --- |
| Managed | Lifecycle | The entity is an active snippet instance linked to a pinned package; no detach decision exists | Inherited knowledge anchors its provenance; conformance and freshness are evaluated separately |
| Reconfigured | Operation | Bindings or parameters changed; a new instance with the new configuration and the same entity is created | New instance and pin; affected obligations are revalidated; old instance and evidence remain historical |
| Extended | Operation and composition | Declared implementation slots are filled by custom or child entities in a new parent instance | New parent instance and lock entry; parent remains managed and its generated region unchanged; parent composition obligations still apply, and inherited guarantees do not cover the fills |
| Diverged | Integrity finding | The generated region no longer matches the pinned expected form (`source_modified`), or a protected artifact changed (`protected_artifact_modified`) | Affected inherited evidence is not current; `source_modified` can be repaired, replaced or detached; protected changes block certification until approved and revalidated |
| Detached | Lifecycle | An authority decision assigns local ownership; it does not validate an edit | History retained; no active pin, automatic upgrades or compatibility relation; current inherited evidence no longer applies and project-stage evidence is required |
| Local | Lifecycle | Code with no snippet binding, owned directly by the project | Ordinary project evidence and architecture rules; no inherited snippet guarantees |
| Stale | Freshness | A relevant evidence input changed and the prior result is no longer current | The affected obligation cannot be certified until fresh evidence exists |

A managed entity can be diverged and stale at the same time; these findings are reported separately and are never stored as a label that someone can edit. The concrete integrity findings are `source_modified` when the generated region differs outside an authorized slot, `protected_artifact_modified` when a validator, test, benchmark, contract, acceptance criterion or required documentation no longer matches its pinned digest, `artifact_missing` when the source, package or generator needed for comparison is unavailable, and `ambiguous_identity` when the source cannot be matched unambiguously. A direct edit that changes generated code is divergence, not an extension.

A declared implementation slot is part of managed composition. Filling it is an explicit instance operation that creates a new parent instance record and lock entry with the updated slot binding and child pin, and links a separately identified child or custom entity with its own evidence. The parent's generated region stays unchanged and the parent remains managed; parent composition obligations still apply, but inherited guarantees do not cover the fill. Adding or changing code outside declared slot regions is never an extension. Editing protected documentation, tests, validators, contracts or acceptance criteria is also never an extension: it blocks certification until a new authorized version or variant and approval exist, and detach is not a remedy for it. After a valid reconfiguration is expanded and revalidated, the new instance is managed with its own conformance and evidence; the operation remains in history.

An available newer snippet version is an update opportunity, not evidence staleness: the pinned version's evidence remains valid for that version. Availability and deprecation are timestamped registry observations, not lock state. A project policy may require a minimum version or an upgrade deadline; the instance then has a policy gap, reported separately from stale evidence and not closed by relabeling it.

## Custom implementations

Not every entity comes from a snippet. A custom implementation has the same permanent identity, owner, purpose, contracts and evidence as a generated one, and no inherited snippet guarantees.

```toml
[entity]
id = "fn_01925"
owner = "execution.risk_engine"
purpose = "Calculate the daily risk multiplier"

[implementation]
origin = "custom"

[requirements]
implements = ["RISK-042"]
```

Purpose and contracts are declared intent. They are recorded when the entity is created or adopted and changed only through an approved transaction; an edit to the body does not silently rewrite them. An implementation agent filling a slot may propose purpose or contract clarifications, but the owner, purpose, contracts and acceptance checks are declared or approved independently of the implementation. Contracts inferred from code are observations, not protected specification. Markers and source-binding hints carry identity through changes, and evidence for affected guarantees becomes stale. Repeated custom implementations can be proposed for extraction into a snippet, but publication still requires the contracts, validation and independent acceptance described under [registry growth](snippets.md#registry-growth).

## Authority and protection

Git stores what was written; it is not an access-control boundary. The engine enforces authority in its transactions and at merge and certification; it does not rely on Git to prevent a write. An external commit or hand edit is detected and blocked when the required authority or trust cannot be verified.

> [!IMPORTANT]
> A claim advances only through accepted evidence and any authority the change requires, verified by the project's trust root. An unaccepted candidate or an unauthenticated edit adds nothing, however it is committed.

| Artifact | Authored or produced by | Accepted when |
| --- | --- | --- |
| Intended architecture, requirements, contracts, required documentation, acceptance criteria, budgets, policies, ownership and retirement | Architect or human under the authority policy, through an approved transaction | Independent of the implementation they govern; protected changes carry a verified approval |
| Snippet package, specification, required documentation, validators, benchmarks and registry-stage evidence receipts | Snippet author for package content; deterministic engine for registry-stage receipts | Published with its validation and evidence; callers bind or select variants, never edit them |
| Source implementation | Engine for generated code; implementation agent inside an assigned slot for custom code | Applied through a semantic transaction; direct edits are external changes |
| Entity, instance, generation, transaction-claim and lock records | Engine | Created by an approved instantiate, reconfigure, upgrade, replace, detach or retirement operation |
| Evidence receipts | Deterministic engine, including when executed by attested CI | Trusted producer, matching input manifest, stage and coverage, policy-satisfying result |
| Acceptance decisions | Independent acceptance authority or human named by the policy, not the implementer | Candidate evidence becomes required evidence only after acceptance; no self-acceptance |
| Observed facts and index | Language adapters and indexer | Rebuilt from source; never authoritative |

An implementer agent may write source only inside its assigned slots and may propose tests, proofs, benchmarks, specifications or contracts as marked candidates. It cannot approve them or certify its own implementation. Candidate evidence becomes required evidence only after independent acceptance by an authority named in the protected policy who did not author the candidate; authorship does not disqualify evidence that passes that acceptance. An application acceptance test is authored independently of the implementation.

An authority policy, itself protected, names the roles or identities permitted to approve each protected field and the engine or CI producers whose execution and attestations are trusted. Approvals, detach and retirement decisions, and acceptance decisions carry a verifiable identity, such as a signed decision record or an engine-issued record under workspace control, and are verified at read, merge and certification; a self-declared author is a candidate, not authority. The root that binds those identities to keys or harness roles is established outside the repository, or by the trusted harness or CI, and referenced from project policy; a file in the same writable tree does not establish its own root. Trusted CI is not a separate certifier: it runs the deterministic engine under the protected policy and attests the run, inputs and outputs, while the engine determines the verdict. Changes to a specification, validator or verification policy require the snippet author or recorded human approval. Approval invalidates prior evidence for the affected obligations. In a harness-controlled workspace the engine enforces write permissions; external Git writes are detected and blocked when authority cannot be verified. Instance, generation, lock, claim and decision records name the producer operation. A missing or unverifiable trust context blocks certification rather than granting it.

A direct edit to a protected requirement, contract, required documentation, acceptance criterion, validator, test, benchmark, budget or verification policy by any writer, including an architect, is an external change until the authority policy records an approval; until then it is not ordinary staleness, and certification is blocked. A hand-edited receipt is invalid even if its digest is consistent; it is superseded by a new receipt from a trusted producer. A hand-edited lock entry is unauthorized and cannot make evidence current. When a protected artifact and its pin disagree, the finding is `protected_artifact_modified`. These checks apply to commits, merged trees and certification alike, so a change that bypasses the transaction interface does not bypass the rules.

## Evidence records

Package publication separates inputs from outputs so a receipt never has to contain its own digest.

1. Hash a canonical manifest of package inputs, including protected checks, bindings, generation inputs and child pins. Keep the new run’s receipts and outputs outside this input set.
2. The deterministic engine binds each registry receipt to that input digest and the actual execution snapshot. Seal the entire package, including the receipts, with a second digest.
3. Trusted CI externally attests both digests, the receipt digests, producer, policy and run. Pin the complete package and attestation. Verify the input manifest, receipt bindings and seal before reuse.

`.flatcode/evidence/` contains the project's durable evidence set: receipts for local reruns at registry stage as well as instantiation, composition and project stages, the protected required-evidence and acceptance policy, acceptance decisions, and any artifact the policy requires. Published registry receipts stay in the locked package. A consumer rerun creates a separate record at the original stage and never alters that package. If deleting something could change whether an obligation is certified, it is durable, not cache. The local verification cache only memoizes execution; freshness inputs such as the current toolchain and environment are re-read live.

Each receipt identifies the obligation or guarantee, its stage, scope, coverage, bounds, assumptions, result state, issuer, candidate or accepted status, the input manifest and artifact references. Coverage records the required and achieved suites, categories, filters, limits and sampling scope. Failures, timeouts, unsupported checks and pending results are recorded as well as passes. A receipt is usable only for an obligation at its stage and scope; registry-stage evidence never discharges a project-stage obligation. A receipt is scoped to a content-addressed execution snapshot of the exact materialized source, generated and vendored inputs, dependency locks, features, build settings and tool configuration. A Git commit or tree ID is provenance for where the record was introduced, not the execution identity: filters, line endings, LFS content and untracked inputs can make the bytes tools read differ from a tree. A receipt whose input snapshot cannot be reproduced from the recorded commit under the recorded materialization is local and not current for another checkout. Evidence established after a source commit is appended in an evidence-only commit or attested record and references the same input snapshot; the commit carrying the evidence is not an input and does not make it stale.

Receipts are append-only and immutable. A rerun adds a record instead of overwriting a failure, and competing results for current inputs leave the obligation uncertified until the policy resolves them. Revocation or supersession is a new decision or receipt. Receipts are input-bound and are not erased by disagreement: restoring the exact recorded execution snapshot and trust context makes a prior receipt current again unless an explicit revocation or supersession decision says otherwise, and only such a decision voids evidence. Divergence or a protected edit makes affected evidence not current; it does not rewrite history. An evidence ID is unique; a merged record with the same ID and different content is a conflict, not an overwrite.

A receipt records what a run produced; it does not prove who produced it. Committed files are writable. Independent acceptance can make a candidate check required. Only the deterministic engine executes required checks and derives certification. Verify producer attestation or re-execute with a trusted engine. Trusted CI attests the run, inputs and outputs; it does not issue verdicts of its own. Registry-stage receipts are trusted through the registry's attestation or re-execution under the project's trust policy. Without trusted attestation, a fresh clone or changed trust context reports the record as recorded but unattested and does not claim certification until the required checks run or their attestation is verified. A cold index or missing receipt yields pending or unknown, never certified.

Raw artifacts can be large and may contain secrets, so they follow a retention policy: committed, kept in Git LFS or a content-addressed store, or archived by CI, with digest and availability recorded. Some evidence classes require an artifact, such as a proof trace, coverage data or raw samples for a statistical rule; missing a required artifact makes the result unverifiable, not current. Where the policy does not require the artifact, its absence limits inspection: re-execution establishes a new receipt and artifact, not the missing original. Logs and artifacts are redacted before storage. Clearing `.flatcode/cache/` discards execution memoization but not the durable evidence set.

A receipt counts only for its recorded inputs, stage, coverage, scope and producer. Changing a locked package, binding, source region, specification, required documentation, validator, runner profile, toolchain or other recorded input makes dependent evidence stale; an unauthorized change to a protected artifact blocks certification outright. Certification is recomputed from the durable evidence set, current effective obligations, live observations and policy; it is never stored in a receipt or an index row. See [Verification](verification.md#certification).

## Transactions, Git and merges

A semantic transaction applies source, markers, project records, lockfile and locally established evidence receipts in an isolated working state. It validates a content-addressed execution snapshot and commits the tracked representation that reproduces that snapshot under the project's recorded materialization. The transaction commits from the validated snapshot, not from the general working index, so unrelated dirty or untracked state is not swept in. A change arriving during validation invalidates the transaction or is left as an external change. The local index is rebuilt or updated after that commit. Git is the atomic tree and ref boundary; SQLite is not part of it. A process that stops before the commit leaves an uncommitted working tree, which the engine treats as an external change rather than as accepted state.

Git filters, line endings, LFS pointers and generated or untracked inputs can make committed bytes differ from the bytes tools read. The materialization recipe, including attributes, filters, LFS objects and generated inputs, is part of provenance. Evidence is portable to another checkout only when that recipe reproduces the validated snapshot; evidence for inputs that were not committed is local and must be re-established. CI uses the same recorded materialization. A claim supported only by local materialization is marked local and is not current for another checkout; portable increments commit the inputs their evidence depends on.

Each transaction commits a small claim record under `.flatcode/transactions/` naming its targets, obligation stages, receipt digests, authority references and result. The claim and the evidence it cites are committed together; evidence established later is appended with a new receipt and an acceptance or claim record rather than by editing the original claim. The claim stays durable without the index, which summarizes it.

Evidence established after the source commit, such as an attested CI execution of the deterministic engine or a measurement on target hardware, is appended in an evidence-only commit or attested record. It references the input snapshot it validated; the commit that contains the evidence is not an input. A direct write to a protected artifact is an external change; the authority rules above determine whether it can be accepted. See [Authority and protection](#authority-and-protection).

Git merges files, not architectural transactions. A merge can combine a source change from one branch with metadata, a lockfile or evidence from another. After checkout, merge, pull or a direct edit, the engine validates that markers, source, instance records, generated regions, lockfile and evidence agree before reporting current state. Validation runs at read and certification time as well as at merge; repository hooks are not relied on. Evidence follows its input manifest, not a branch or commit identity: a merge, rebase, cherry-pick or revert preserves a receipt only when that manifest is unchanged and its trust context still holds. Disagreement is drift or conflict, and affected evidence is historical or stale.

| Disagreement after a change | Response |
| --- | --- |
| Source and metadata merge from different intentions | Report drift with the affected entities; resolve through an approved transaction |
| Duplicate entity IDs or conflicting markers | Freeze the affected association; require human or architect resolution; never renumber silently |
| Competing instances replace the same predecessor or claim one entity | Keep both records; block certification until an identity decision chooses the lineage |
| Immutable records share an ID with different content | Treat as a conflict; equal content deduplicates, different content must not overwrite |
| Lockfile and instance records diverge, or pins merge inconsistently | Resolve through an explicit instance or lineage operation, never auto-refresh; treat affected evidence as stale until repaired |
| Generated region differs from its generation digest | Report source_modified unless the difference is an authorized slot region; affected inherited evidence is not current |
| Protected artifact differs from its pinned digest | Report protected_artifact_modified; block certification pending approval and fresh evidence |
| Unresolved conflict markers or malformed records | Block the affected records; do not parse or trust a partial merge |
| Evidence from a branch no longer matches the merged input manifest | Keep it historical; revalidate or re-establish evidence for the merged inputs |
| Index is missing, old or built for another branch | Rebuild or incrementally refresh from the current working tree before answering current-state queries |

Stable IDs are allocated to make collisions across independently developed branches unlikely, but a merged tree is still checked. A duplicate ID or marker requires an explicit identity decision, never a merge heuristic or auto-renumbering.

Merged immutable records, including instances, claims, decisions, acceptances and receipts, are append-only sets keyed by ID: equal content deduplicates, and the same ID with different content is a conflict. The engine validates referential integrity at read, merge and certification. A reference that no longer resolves, or that claims current applicability to a retired identity, is reported as a dangling or unresolved finding; it is never automatically deleted or reassigned.

## Query index and API

The local index is a projection of the project records and source as they exist in the working tree, the lockfile and available pinned packages, evidence receipts and policy, and language-adapter analysis. Committed and uncommitted state are distinguished in its results. The current implementation choice is SQLite, but the public contract is the query API; the database schema is not a public interface and may be rebuilt on any engine upgrade.

The projection can hold entities, relationships, snippet definitions and instances, bindings, contracts, obligations, validators and checks, execution profiles, evidence, source mappings, implementation slots, requirements, decisions and approvals, lineage, retired entities, unresolved items, transaction claims, and a verification cache. Each projected fact carries an origin label: declared, authority, inherited, observed, receipt or derived. Materialized inherited knowledge stays labelled, and observed facts are replaced on reindex rather than trusted as intent. The index records a content-snapshot key: digests of canonical records, source including uncommitted and untracked inputs that affect the result, configuration, extractor and engine versions, and the pinned package and required-artifact manifests on which an answer depends. A query that claims current state verifies that key against the working tree and re-reads freshness observations such as toolchain, environment, package availability and required-artifact availability; a commit ID alone would miss filtered, uncommitted or untracked inputs. Results carry the snapshot, dirty state, extraction coverage and any unavailable package, tool or required artifact. Inherited knowledge, conformance and required-artifact evidence are unknown or unverifiable when those inputs are unavailable.

The index is local to a checkout and may be discarded. Rebuilds are atomic from a reader's perspective: a query sees a complete snapshot or an explicit stale or rebuilding status, and concurrent rebuilds are serialized. Deleting and rebuilding the index reproduces the query-relevant state from durable inputs; a missing durable input yields pending or unknown, never certified. Rebuilds may be incremental for speed, but correctness never depends on cached derivations or observations. A parse or adapter gap is reported as unknown coverage, not as no callers or no provenance.

The engine can answer deterministic questions over the graph without calling a model: which functions use a snippet or version, which instances have integrity findings, which entities use a deprecated or superseded package, which evidence depends on an entity, which functions can reach mutable account state, which requirements lack implementation or evidence, and which snippets have compatible measured alternatives. Questions that depend on unrecorded facts return a gap. A performance comparison uses compatible measurements rather than declared complexity. Agents still read source when implementing novel logic or filling a slot; they do not need to infer purpose, provenance or established guarantees that the graph records.

`architecture.inspect` is a read view over this projection. Its shape is illustrative:

```yaml
component: OrderBook
functions:
  - name: find_price_level
    entity: fn_01842
    instance: inst_00912
    purpose: Locate a price level in the order book
    snippet: collections.search.binary@1.3.0
    bindings:
      collection: price_levels
      target: requested_price
    characteristics:
      time: O(log n)
      allocations: 0
    guarantees: [correct_index, no_allocation]
    evidence:
      correct_index: current
      no_allocation: current
```

The function name and bindings come from the source and project records; characteristics and guarantees are inherited from the pinned snippet; evidence state comes from the verification graph, scoped to its inputs. An agent can therefore know what a function is for, how it was constructed and what has been established without reading the implementation or inferring intent. Inherited claims are reported as inherited; they do not become measured results. `current` means accepted evidence whose manifest matches the current execution snapshot and whose producer is trusted or whose checks have been re-executed; the API also reports whether the evidence is attested or recorded, and whether extraction coverage is complete. For ambiguous investigation and candidate comparison, the [specialist](specialist.md) uses the same API and returns references to the same records.

## Layer boundaries

The identity, provenance and reconciliation model belongs to the language-neutral domain. It does not know about TOML, SQLite, Git, Cargo or Rust comments. Outbound ports for project records, the query index, source mappings, evidence receipts, artifacts and transactions belong to the application layer. Filesystem and Git storage, the SQLite projection, Rust markers and canonical comparison, and verifier and measurement adapters implement those ports. Query operations are inbound interfaces.

The `.flatcode/` paths, TOML serialization, marker syntax, digest algorithms and SQLite schema are adapter choices. The domain requires content identity, equality and provenance semantics, not a particular hash, database or comment syntax. Another language provides its own marker and source mapping; another index implementation can replace SQLite without changing the API. This separation follows [Law 3](../../AGENTS.md), and it is why the index can be discarded without weakening the architecture.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Identity | Generate UUIDv4 identifiers. On collision, freeze the association. An approved transaction assigns the unrelated creation a fresh ID and remaps references while preserving history. |
| Q2 · Generated regions | Pin a map from instance symbols to files, items, expansions and slot boundaries. Compare all covered regions. Report unmapped output as unknown. Promote helpers only for project roles or contracts. |
| Q3 · Retention | Keep decisions, receipts and manifests. Store required traces, coverage and samples by digest under access control through the claim and audit period. Redact logs and expire optional artifacts by policy. |
| Q4 · Freshness | Reuse hashes only for immutable subtrees or reliable change tracking. Rehash affected inputs, rescan on gaps and refresh live trust, environment and availability on every current query. |
| Q5 · Offline use | Resolve exact pins from verified cache or registry. Vendor the full digest-checked closure for offline regeneration. Missing packages leave affected claims unresolved. |
| Q6 · Trust | Pin external trust roots and allowed roles, keys, producers and scopes. Check signed decisions, attestations, policy and revocation on read, merge and certification. A rerun cannot grant missing authority. |
| Q7 · Snapshot | Materialize an isolated tree with pinned attributes, filters, line endings, LFS objects, locks, generators and declared inputs. Compare actual byte manifests in CI. Unreproducible inputs limit evidence to the local run. |

## Related documents

- [Architecture model](architecture-model.md)
- [Snippets](snippets.md)
- [Documentation and comments](documentation.md)
- [Performance](performance.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)
- [Development lifecycle](development-lifecycle.md)
- [Specialist](specialist.md)

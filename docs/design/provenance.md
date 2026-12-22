# Provenance and storage

> Recover a project's intent, bindings and evidence from Git, the source and the pinned packages.

The [first insertion](../scope.md#first-working-change) should survive a fresh checkout. Start with versioned TOML, exact pins and a rebuildable view. The engine can read a small project directly before it needs a persistent SQLite index.

## At a glance

```mermaid
flowchart TB
    subgraph Durable["Committed to Git"]
        Records["Records, pins and receipts"]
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

| Information | Authoritative source | On a fresh checkout |
| --- | --- | --- |
| Purpose, ownership, requirements, contracts, architecture and approvals | Committed project records and verified decisions | Read the declared intent and check authority. |
| Current implementation, signatures and relationships | Actual source, tests, dependencies and generated inputs | Re-extract facts. Use markers and saved locations only as recovery hints. |
| Inherited contracts, validators, documentation and measurements | Immutable packages pinned by the lockfile | Resolve exact packages. Report missing inputs. |
| Scope and result of a run | Package or project receipts and required artifacts | Check the producer, policy, coverage, inputs and availability. |
| Claims made by a transaction | Committed claim records | Keep the claim for audit. Recompute whether it still holds. |
| Search results, freshness and certification | Derived from the current inputs above | Rebuild the view. Discard stale cached answers. |

Git restores declared state without the original database or agent. Regeneration and reuse also need the pinned inputs. Only an [approved reconciliation](architecture-model.md#intended-observed-and-reconciliation) changes intent based on observed source. A decision can authorize a change. Fresh evidence must establish the changed guarantee.

## Repository layout

These paths describe the storage adapter. Group records for review and merge. Create only the records the change needs.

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

Commit the records and source together. Ignore `.flatcode/cache/`. Version the serialization schema. Keep large artifacts by digest under the retention policy below.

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

An ID survives a rename, move or replacement while the role and owner remain the same and any interface change is compatible or approved. Splits, merges and new roles require a recorded lineage decision. Preserve predecessors and retire unused IDs permanently. Detaching keeps the entity ID. Handle collisions under [Q1](#m1-decisions).

Compare generated regions against the pinned generation manifest and expected digest. The language adapter defines the canonical form. Ignore formatting and ID markers for this comparison. Include behavior, constants, macro output, required docs and executable examples. Tools still validate the actual materialized bytes.

A missing generator or package leaves conformance unknown. A different generator, dependency or toolchain can change expansion without a source edit. Report the changed input and revalidate before attributing divergence to the author.

## Source markers

Add one ID marker to each project-level entity the engine creates or adopts. Keep private generated helpers scoped to their instance until they carry a project role, requirement or contract. A Rust marker appears before the whole group of outer attributes and doc comments. This illustrative fragment shows placement.

```text
// flatcode:id=92d92b4a-70c5-4761-87b7-d18cc2015869
/// Counts complete pages of jobs.
pub fn full_pages_for_items(…)
```

The adapter attaches the marker to the syntax item. Keep purpose, ownership and history in records. Move the marker and update the binding hint together. If an expansion cannot hold a marker, use its generation map and instance binding. Report unknown coverage where neither works.

A marker alone cannot create, adopt or reassign an identity. Missing, unknown, duplicate, incompatible or conflicting markers are drift. Suspend dependent claims, apply the [identity recovery rule](architecture-model.md#m1-decisions) and restore the association through a transaction. A handwritten item can be adopted only through an accepted change.

## Snippet provenance and the lockfile

This abbreviated example shows what a reader can recover about the job list. The package version illustrates a pin. It does not identify a published package.

```toml
[entity]
id = "fn_01842"
owner = "job_list"
purpose = "Count complete pages of jobs"

[source_binding]
file = "src/job_list.rs"
symbol = "job_list::full_pages_for_items"

[instance]
id = "inst_00912"
snippet = "numeric.floor_div"
version = "1.0.0"

[bindings]
dividend = "item_count"
divisor = "page_size"
quotient = "pages"
```

Inherit the mechanism's contract and checks from the package. Store application requirements against the project entity. A job list that must display every item needs a different rounding contract.

Each instance is immutable. Upgrade, replacement, reconfiguration and slot fill create a new record with a `replaces` link. The project entity points to the new instance. Filling a slot links an independently identified child or custom entity. Update the parent and affected ancestors, pin the new closure and recheck composition. Historical records, pins and receipts remain attributable.

The engine writes `.flatcode/snippets.lock` only through explicit instance operations. Validate the complete closure before use. Pin these inputs for each active instance.

- Entity and instance IDs, package ID, exact version, immutable registry locator and revision.
- Digest of the sealed package including implementation, contracts, parameters, required docs and examples, validators and runner requirements, benchmark sources, workloads, declarations, generators, slots and registry receipts.
- Binding, slot-fill, generation manifest and expected output digests, plus resolved child IDs and pins.
- Selected validation and benchmark variants and the registry attestation where available.

A branch or tag can move. Indexing, merging and publication of newer versions never move an existing pin. Dependency locks, toolchains and run profiles are separate receipt inputs.

### Management labels and freshness

Report each dimension separately. A managed function can diverge while its earlier evidence becomes stale. No editable status field grants approval.

| Dimension | Values and response |
| --- | --- |
| Ownership | `managed` uses a pinned instance. `local` has no inherited guarantees. `detached` retains the history of an authorized transfer to local ownership. |
| Operation | `reconfigured` changes parameters. `extended` fills a declared slot. Both create a new instance. Extension preserves the protected generated region and requires evidence for the fill. |
| Integrity | `source_modified` means the generated region diverged outside a slot. Repair, replace or explicitly detach. `protected_artifact_modified` blocks certification until approved and revalidated. Detach cannot resolve it. |
| Availability | `artifact_missing` or `ambiguous_identity` leaves the affected comparison unresolved. |
| Freshness | A relevant input change makes affected evidence `Stale`. A new release alone leaves old evidence intact. Record deprecation, minimum-version policies and deadlines separately. |

Detaching ends active pinning, inherited evidence and automatic upgrades. The project must establish its own evidence. See [snippet operations](snippets.md#versions-and-upgrades).

## Custom implementations

The scheduler's `is_due` rule has an owner, stable ID, purpose, contract and independent acceptance even when no snippet supplies it. An implementation edit cannot silently change those facts. Inferred contracts are observations. Extract repeated logic only through [package review](snippets.md#registry-growth).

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

An implementer can fill assigned slots and submit candidate tests, proofs, benchmarks or specification changes. A separate authorized reviewer must accept candidate evidence before it becomes required. Application acceptance tests have independent authors. Specification, validator and verification policy changes require the snippet author or recorded human approval and invalidate affected evidence.

Project policy identifies permitted roles, keys, producers and scopes. The trust root comes from outside the writable tree. Verify decision and producer identity, including revocation, at read, merge and certification. Record the operation behind each instance, generation, lock, claim and decision. Missing authority blocks the claim.

Enforce write access in the harness. Detect unauthorized external changes even after a commit. A direct edit to protected material, including a budget, required example or validator, blocks certification until approved and revalidated. Reject hand-edited locks and receipts even when their digests are internally consistent. Only a trusted new run can replace an invalid receipt.

## Evidence records

Package publication separates inputs from outputs so a receipt never has to contain its own digest.

1. Hash a canonical manifest of package inputs, including protected checks, bindings, generation inputs and child pins. Keep the new run’s receipts and outputs outside this input set.
2. The deterministic engine binds each registry receipt to that input digest and the actual execution snapshot. Seal the entire package, including the receipts, with a second digest.
3. Trusted CI externally attests both digests, the receipt digests, producer, policy and run. Pin the complete package and attestation. Verify the input manifest, receipt bindings and seal before reuse.

Store project receipts, protected policy, acceptance decisions and required artifact references under `.flatcode/evidence/`. Published receipts stay in their package. A consumer rerun creates a project receipt at the original stage.

| Receipt field | What to retain |
| --- | --- |
| Claim | Obligation, stage, scope, bounds, assumptions, issuer and candidate or acceptance references |
| Coverage | Required and executed suites, categories, filters, limits, seeds and sampling scope |
| Inputs | Content-addressed execution snapshot and [dependency manifest](verification.md#incremental-verification) |
| Outcome | Specific [result state](verification.md#result-states), including failures and timeouts. Report unrun obligations as pending. |
| Artifacts | Required proof traces, coverage or samples by digest, location, availability and retention policy |

Keep the policy and anything needed to decide a claim durable. Redact logs before storage. Use access-controlled storage, Git LFS or CI archives as appropriate. Missing required artifacts block the claim. Expiring an optional artifact limits inspection. A rerun creates a new record and cannot restore the original artifact.

Receipts are immutable and append-only. Keep failures. Conflicting results on current inputs block the claim until policy resolves them. Record revocation and supersession separately. Restoring exactly the original inputs and trust context can restore applicability unless revoked or superseded. Never transfer a receipt to a new instance merely because its role is unchanged.

Check the trusted producer's attestation or re-execute under a trusted engine. An unattested result in a new checkout remains recorded and uncertified. The engine alone [derives certification](verification.md#certification) from durable evidence, current inputs and policy.

## Transactions, Git and merges

1. [Validate in isolation](semantic-editing.md#transactions). Hash the actual bytes read by tools, including generated and vendored inputs. Record filters, attributes, line endings, LFS objects, locks, build settings and untracked inputs that affect the result.
2. Commit only the tracked representation of the validated snapshot with its records, markers, lock, claim and local receipts. Check the base before updating the ref. Exclude unrelated edits. An interrupted transaction leaves unaccepted work.
3. Refresh the disposable index after the Git commit. Reproduce the same materialization in CI. A result that depends on unreproducible inputs stays local.
4. Append later evidence, such as a target measurement, in a new receipt and acceptance or claim record referencing the tested inputs. The commit carrying that receipt is separate from the execution snapshot.

Recheck integrity on read, checkout, merge, pull, external edit and certification. Git history alone cannot establish freshness. On a rebase, cherry-pick or revert, reuse a receipt only if its input manifest and trust context still match.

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

Deduplicate identical immutable records. Check every reference. Report missing or retired identities as unresolved and preserve the original references for resolution.

## Query index and API

Project queries inspect current files. The optional `FLATCODE_CACHE_DIR` stores one SQLite file per canonical checkout path. Use a trusted, private directory outside the project. Cached declarations can include signatures, comments and call locations. Deleting the database clears them, including entries for removed files.

Each query checks file contents and the extractor format before reusing parsed declarations. It rebuilds links and checks drift against the applied manifest. A missing, busy or unreadable cache falls back to parsing. No cache entry can establish verification evidence. Catalog search maintains its own in-memory index.

For `job_list.full_pages_for_items`, return the entity and instance, exact pin, input bindings and positive page size obligation. Distinguish the inherited quotient guarantee from the caller's check. Show the result, scope and producer status for each. An inherited performance declaration is never a measured result.

Tag facts as declared, authority, inherited, observed, receipt or derived. Include the snapshot, dirty state, extraction coverage and unavailable inputs. Key each snapshot by canonical records, source including relevant local edits, configuration, extractor and engine versions, manifests, pins and required artifacts. Refresh live trust, environment and availability before answering a current query.

Serialize concurrent rebuilds. Readers see a complete snapshot or explicit stale or rebuilding status. Rebuild from durable inputs after deletion. Incomplete extraction means unknown coverage. It cannot justify an empty caller list. Use the same API for humans and the optional [specialist](specialist.md).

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

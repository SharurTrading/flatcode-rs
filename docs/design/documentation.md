# Documentation and comments

> How Flatcode produces idiomatic API documentation, preserves useful comments and validates documentation examples.

The [first insertion](../scope.md#first-working-change) binds the public description, names, units, preconditions and examples together. The Rust adapter renders them under the [Rust idioms guide](../rust-idioms-and-patterns-review.md). This is the design for generated code.

## At a glance

```mermaid
flowchart TB
    Facts["Protected contract facts"] --> Render["Render with current bindings"]
    Snippet["Snippet docs and examples"] --> Render
    Overlay["Project overlay"] --> Render
    Render --> Docs["Idiomatic rustdoc comments"]
    Docs --> Checks["Required sections, links and doctests"]
    Impl["Implementation model"] -.-> Why["Local why comments"]
```

## What lives in source

| Form | Role | Source of truth |
| --- | --- | --- |
| `///` outer doc comments | Public API documentation for items, fields and variants | Documentation model and project overlay |
| `//!` inner doc comments | Crate and module overview | Project or snippet documentation |
| `//` comments | Why, invariants and trade-offs that the code cannot express | Local implementation |
| Safety and justification comments | `// SAFETY:` and reasons for lint suppressions | Required obligations and the style guide |
| Stable-ID marker | Minimal machine-managed entity anchor, such as `// flatcode:id=...` in Rust | Language adapter, under committed identity records |

Full provenance — snippet version, bindings, generation history and evidence — is not written into prose comments. It lives in the committed project records and lockfile; the ID marker is only an anchor and carries no snippet, generation or review notice. See [provenance and storage](provenance.md).

Public documentation is part of the interface contract. It is not a summary written after the implementation to describe what the code happens to do.

## How documentation is assembled

Documentation comes from four layers:

- **Protected facts** determine required sections: parameter names and types, guarantees, assumptions, error conditions, panic conditions and safety requirements.
- **Snippet documentation** provides versioned, idiomatic prose and examples for the mechanism. It is written against the parameter schema, so input references can be rendered with the current bindings.
- **Project documentation** provides domain purpose, input meanings and units for a bound interface. It is versioned with the architecture and survives replacement of the implementation.
- **Local implementation comments** explain why unique code is written as it is. They are not public contract documentation.

The engine renders these layers through the language adapter. The core stores documentation blocks without assuming a syntax such as `///`; the Rust adapter renders rustdoc comments. The project summary takes precedence over a generic snippet summary for a bound item, but no layer may override protected facts. A fallible contract cannot lose its error section because a snippet or project supplied no prose.

The engine does not derive public documentation from the implementation body. If an interface has no required summary or documentation, it is incomplete; an implementation model is not asked to invent one by reading the code. Missing required documentation blocks publication in the same way a missing contract does.

## Inputs and required sections

Describe inputs in prose, using the parameter names in backticks and stating units or preconditions that the type cannot express. Rustdoc has no idiomatic `@param` or `@return` tags. A short `# Arguments` heading is acceptable when a long parameter list genuinely needs structure, but it is not required.

Documentation sections are driven by the contract:

| Condition | Required section |
| --- | --- |
| The item is fallible | `# Errors`, naming the conditions and error variants |
| The item can panic | `# Panics`, with the conditions |
| The item is unsafe | `# Safety`, with the caller's obligations and the operation's requirements |
| The item has a public example | `# Examples`, with executable code |

For the job list, the public summary should say **Count complete pages of jobs**. This illustrative rustdoc fragment assumes a bound function that accepts a positive page size. The caller checks that precondition. The panic section applies to this example because the underlying unsigned division panics on zero.

````rust
/// Counts complete pages of jobs.
///
/// A final partial page does not count. `item_count` counts jobs and
/// `page_size` is the number of jobs that fit on a page.
///
/// # Panics
///
/// Panics if `page_size` is zero.
///
/// # Examples
///
/// ```
/// # use job_list::full_pages_for_items;
/// assert_eq!(full_pages_for_items(13, 6), 2);
/// ```
````

Doc examples are tests. The guide's `RP-IDIOM-DOCS` rules apply: examples compile, run and assert the behavior they claim. Public examples cannot use `ignore`. Reserve `no_run` for examples with no behavior claim or a real external boundary, and state why. A runner such as Nextest does not execute doctests, so the execution profile must run the doctest category separately or be reported as incomplete. Examples may use hidden setup lines, but they must not teach `unwrap`, panic-family calls, floating-point money or unsafe code.

## Idiomatic comments

- Use `///` and `//!`; do not use block doc comments or generated banners.
- Write a short first-line summary in the present tense, describing the contract rather than the implementation. Avoid "This function ...".
- Put inputs and return values in prose. Use intra-doc links for types, traits and functions instead of repeating paths.
- Document public fields, enum variants and modules when they are part of the interface. For a trait implementation, rely on the trait's documentation unless the implementation has behavior or requirements that differ.
- A private helper rarely needs rustdoc; add a comment only when it explains something the name and types do not.
- Comments explain why, invariants, performance caveats and safety conditions. Do not narrate the code or restate its types.
- Put a `// SAFETY:` comment on every unsafe operation and a justification on every lint suppression, as the [Rust guide](../rust-idioms-and-patterns-review.md) requires.
- Do not put review check IDs, book citations, snippet version numbers, generated-by notices or commented-out code in source comments. Review threads carry check IDs; committed records carry provenance.
- The stable-ID marker is a machine-managed anchor, not documentation. Its syntax and placement belong to the language adapter, and it carries only the entity ID. Placing it must not separate a doc comment from the item it documents or turn it into generated-by prose.

Comments are not a channel for instructions to later agents. When source is put in a model's context, comments are untrusted text; protected specifications, constraints and the harness API remain the authority.

## Who writes what

Snippet authors, architects and project authors define the interface documentation and its examples. Implementation models read that documentation and write only the unique implementation logic and local why comments. They may propose a documentation improvement or a candidate example, but they do not rewrite protected public documentation, weaken required sections or summarize a function from its implementation.

The engine may render, validate and compare documentation blocks. It does not invent factual claims about errors, panics or safety. A human editing documentation directly is handled as a source change and reconciled; changing a documented guarantee requires the corresponding contract change and fresh evidence.

## Change and preservation

Documentation is attached to entities, not to line ranges. Semantic operations keep doc comments attached through moves and renames. Generated documentation is regenerated when bindings, contracts or project overlays change; binding references and intra-doc links are part of that rendered output. The stable-ID marker travels with the same entity and is re-emitted by semantic operations; its Rust placement is governed by the language adapter. See [provenance and storage](provenance.md).

Project overlays survive snippet upgrades because they belong to the architecture. Local implementation comments belong to the implementation and may be replaced with it; information that must survive replacement belongs in an overlay. Free-form prose that becomes inaccurate after a rename or contract change is presented for review rather than silently rewritten.

Documentation examples participate in validation. Changing or removing a required example invalidates its evidence, and a failing doctest fails the relevant check. A missing required section, a broken intra-doc link or a failed rustdoc check blocks publication or release.

## Ownership and checks

- [domain/snippets](../../src/domain/snippets/README.md) owns snippet documentation templates and required doc sections in the package model.
- [domain/architecture](../../src/domain/architecture/README.md) owns project documentation overlays and their entity identities.
- [domain/symbols](../../src/domain/symbols/README.md) attaches observed doc comments to symbols.
- [application/editing](../../src/application/editing/README.md) plans documentation rendering and comment-preserving edits.
- [adapters/languages/rust](../../src/adapters/languages/rust/README.md) renders rustdoc comments, emits the Rust ID marker, preserves attachment and resolves Rust-specific links.
- [adapters/verifiers/rust](../../src/adapters/verifiers/rust/README.md) owns rustdoc, intra-doc link and doctest checks for Rust.
- Committed provenance, source identity and generation records follow [provenance and storage](provenance.md).

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Summary | Keep the mechanism in the template. Prefer the project overlay for the business action, input meanings and units. Preserve contract facts. |
| Q2 · Marker | In Rust, place one ID line before the entire outer attribute and doc group. Verify syntax attachment after formatting, including around inner module docs. |
| Q3 · Prose drift | Check structured facts, names, units, links and examples. Flag affected free text for owner review. Required prose waits for that review because arbitrary contradictions can escape automation. |
| Q4 · Replacement | Keep comments with unchanged or detached code. Show dropped comments in the diff, move lasting rationale into the overlay and check safety and lint reasons against the replacement. |
| Q5 · Performance | Render declared bounds with assumptions. Link measurements to an immutable report with workload, environment, profile and freshness. Mark stale results historical. |

## Related documents

- [Architecture model](architecture-model.md)
- [Provenance and storage](provenance.md)
- [Snippets](snippets.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)
- [Development lifecycle](development-lifecycle.md)

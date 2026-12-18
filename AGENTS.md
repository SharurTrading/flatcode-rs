# Flatcode — Repository Law

Flatcode is an architecture-first, verification-driven software synthesis engine for small coding models. The engine is the product; models, harnesses and user interfaces are replaceable clients of it.

This file governs development of Flatcode itself: its source, tests, documentation, snippet registry, tooling and release process. It is the binding law for every human and agent working on this repository. It is not the runtime contract for agents that use Flatcode. Those agents receive language idioms, snippets, contracts and validation requirements through the harness API; this file may require how that API behaves, but it is not itself part of it.

Laws are not advisory. When a task conflicts with a law, stop and report the conflict; do not weaken the law, a check, or evidence to make the task pass. This file is the canonical home of the laws. Other documents may explain or operationalize them, but they cannot replace or override them.

## Language posture

Flatcode is language-open. Rust is the only implementation and snippet language for now, and that is deliberate: the first target is for the harness to build itself. No language-neutral core type or API may assume Rust. Rust-specific syntax, semantics, tooling and verifier knowledge belong in Rust snippets, language adapters and Rust validators.

## Law 1 — Rust idioms and patterns (STYLE-IDIOMS)

All Rust code in this repository and every Rust snippet must follow [docs/rust-idioms-and-patterns-review.md](docs/rust-idioms-and-patterns-review.md).

The guide's checks and severities apply to repository code, snippet implementations, validation code, and all code a snippet generates. Compilation, tests or proofs do not excuse an idiom or pattern violation; a Rust snippet is publishable only when its code passes this review. A generator is responsible for the code it emits.

Repository-specific rulings are stated in this file and cited from here. They may be stricter than the guide; where the two address the same point, this file wins. Never edit the guide to store a repository rule or to make a failing change pass.

## Law 2 — Validation travels with the snippet (LAW-VALIDATION)

A published snippet is a validated package, not a template whose correctness is established later by its caller. Its validation is authored with it, versioned with it, and instantiated with it. The harness must make the following true.

1. **Declaration.** The registry must accept a published snippet only if it declares its guarantees, the assumptions under which they hold, and the executable validation that establishes each guarantee. The snippet author selects the required checks according to the implementation's properties and the guarantees being claimed. A claimed guarantee with no required check, or a check that establishes no declared guarantee, is invalid.

2. **Same bindings.** The harness must version implementation and validation together and instantiate them from the same parameters, names, types and bindings. A parameter change that affects behaviour, types or obligations must require fresh evidence for every affected guarantee.

3. **Protected specification and contributed evidence.** The harness must let an agent using a snippet choose parameters and bindings and fill exposed implementation slots. It must protect the snippet's specification, guarantees, assumptions, acceptance criteria, required checks and verification policy from modification by that agent. The agent may write exploratory and regression tests, propose validators, and construct formal proofs against the protected specification, but it may not change the proposition being proven, introduce unauthorized assumptions, weaken a requirement, edit or disable an inherited validator, bypass the verifier, or certify its own implementation. Candidate evidence the agent authors becomes required evidence only after independent acceptance under the protected policy; application-specific acceptance tests are authored independently of the implementation. Changes to a specification, validator or verification policy require the snippet author or an explicitly recorded human approval and invalidate prior evidence. The deterministic verification engine alone executes required validators and determines certification. The harness must prevent indirect weakening through verifier configuration, feature flags, test filters, trusted assumptions, dependency versions or verification scope. On failure, the harness must either have the implementation fixed or report it.

4. **Evidence, not claims.** The engine must produce results per guarantee, scoped to the guarantee, assumptions, bounds, coverage, inputs, snippet version, bindings, dependencies, toolchain, verifier configuration, execution environment, seeds and settings under which they were obtained. A result holds only while those inputs are unchanged, and certification becomes stale automatically when a relevant input changes. Sampled, bounded or model-checked success is evidence at its stated scope and must never be promoted to a proof of unbounded correctness. "Proven" and "passed" must remain distinguishable.

5. **Failure is not success.** The harness must never treat a failed, timed-out, errored, unsupported, stale or unrun required check as satisfying an obligation. A timeout is not a pass. Partial coverage is not proof.

6. **Staged obligations.** The harness must establish obligations at the registry, instantiation, composition and project stages. A composition precondition or cross-component guarantee is not satisfied by a snippet's local validation. The harness must allow a transaction to claim only what fresh evidence at the relevant stage establishes; when a required obligation cannot be established, it must block the completion claim and report the failure.

## Law 3 — Dependency direction (LAW-LAYERS)

Flatcode is a language-neutral core with replaceable tools and interfaces, arranged in four layers:

- `domain` — the pure model and invariants. It has no dependency on another Flatcode layer and no I/O, process, filesystem, network, database, UI, model-provider or language-tooling dependency.
- `application` — use cases and outbound port definitions. It may depend on `domain`, but not on `adapters` or `interfaces`.
- `adapters` — implementations of outbound ports. They may depend on `application` and `domain`, and must not contain policy.
- `interfaces` — inbound entry points. They may depend on `application` and its public domain types, but not on concrete adapters. The composition root wires adapters and interfaces.

Code and tool specifics stay outside the inner layers: Rust syntax, ASTs, Cargo and verifier formats belong in Rust and verifier adapters. The native harness, model providers and LLM-facing behaviour are outer. Ports and traits are introduced for a real boundary or test seam, not speculatively. Tests follow the same direction: domain tests need no I/O, application tests use fakes for ports, and adapters carry their own integration tests.

This law governs Flatcode's implementation. It does not constrain the architecture of projects the harness generates.

## Law 4 — Module layout (STYLE-MODS)

Every directory module uses a `mod.rs` file. Do not declare a module through a sibling `<name>.rs` file and a `<name>/` directory.

A `mod.rs` file contains only module documentation, attributes, `mod` declarations and re-exports. Type definitions, functions, constants, macros and tests live in sibling files. The crate roots `src/lib.rs` and `src/main.rs` keep their entry-point role and are not `mod.rs` files.

## Law 5 — Agent attribution (ATTR-AGENTS)

Every GitHub body authored by an AI agent for this repository carries a plain-text attribution line at the end of the body. The line names the authoring agent and the exact model that produced it, and includes the thinking or effort level when the harness exposes one.

Use this form, omitting the level field when it is unknown:

`Agent: <name>; Model: <exact model identifier>; Thinking: <level>`

When the harness calls the setting effort rather than thinking, use `Effort: <level>` instead. The model identifier must include the exact version and variant exposed by the provider or harness: `GPT 6.3 Astra`, not `GPT 6`. If the harness exposes no model identifier, do not guess and do not post the body; report the missing attribution. The agent name is the name of the authoring agent, not the human operator.

The line is body text, normally the final line, and must not be a title or Markdown heading. It applies to every GitHub body an agent authors, including issue and pull-request descriptions, issue and pull-request comments, discussions and replies, and review-summary bodies. Review attribution belongs once in the review summary body; inline review comments do not repeat it. Do not put this attribution in repository source or documentation files, generated code, rustdoc comments or snippet content.

Reason: readers of a GitHub thread must be able to identify the agent and exact model configuration behind a body. This rule affects attribution of repository communication and review; it does not change the runtime contract, validation or evidence.

## Law 6 — Concise code and comments (STYLE-COMMENTS)

Code in Flatcode's own implementation, tests, scripts and tooling must be understandable from its names, types and structure. Comments explain why, invariants, safety and non-obvious trade-offs; they do not narrate code or make vague names and tangled logic acceptable.

- Keep implementation comments concise: normally one or two lines, and not a 20-line explanation block. If an explanation needs that much space, move it to a design document and make the code clearer.
- Name business values, functions and tests with their domain terms and units. Prefer an accurate name to a comment that decodes a generic one.
- Do not restate the code, narrate every step, leave commented-out code, or keep change history in comments.
- Required safety comments, lint justifications and public API documentation follow Law 1 and its guide. Public API docs may be longer because they document the interface rather than narrate implementation.
- This law governs Flatcode's own implementation, tests, scripts and tooling. It does not change the documentation policy for consumer projects, generated code or snippet packages.

Reason: long comment blocks hide unclear names and drift from the implementation. This rule affects repository code review and maintainability; it does not change runtime validation or evidence.

## Law 7 — Issue and review workflow (WF-GITHUB)

GitHub issues and milestones are the canonical record of work, open questions and follow-ups. [docs/workflow.md](docs/workflow.md) defines the labels, templates, gates and review record; [.github/workflow-policy.json](.github/workflow-policy.json) is the machine-readable policy.

1. **Issue first.** Every piece of work is tracked by an issue, except the one-time M1 workflow bootstrap. An issue states one problem or deliverable and belongs to a milestone. A pull request links at least one open issue. An open question or follow-up is an issue; it is never left only as a caveat in a design document, PR body, comment or review. The M1 baseline's pending design questions are collected in the first M1 issue until its review resolves them; after that review, any remaining question is its own issue.
2. **Mandatory labels.** Every issue carries exactly one `type:*`, one `difficulty:*`, one `priority:*` and at least one `area:*` label, and one milestone. Every pull request carries exactly one `type:*` and one `difficulty:*` label, at least one `area:*` label, and links issues that satisfy the issue requirements. [docs/workflow.md](docs/workflow.md) lists the label values. The gates enforce these requirements; missing issue metadata is marked `status:needs-triage`.
3. **Pull requests.** Pull requests use the repository template and state the summary, linked issues, scope and non-goals, validation, and follow-ups. Architecture, workflow and snippet PRs state their architecture impact; snippet PRs name their batch manifest. Follow-ups are issue links or an explicit "None." A PR that hides a follow-up in prose is not complete.
4. **Gates.** CI runs documentation, script and Rust checks. The PR Gate checks metadata, linked issues, required sections, snippet-batch structure and frontier review. The PR Gate runs from the base revision, so a PR cannot approve itself by changing the gate. A failed, timed-out or unavailable required check is not a pass. Branch protection enforces the required checks once enabled; an admin bypass is not approval.
5. **Frontier review.** Architecture, workflow and snippet changes require a recorded review by the designated frontier reviewer, currently at least Astra 6.3. The reviewer records a verdict in a PR comment with the required marker, reviewer, verdict, reviewed commit and Law 5 attribution. The maintainer applies `review:astra-approved` only after an approving review of the current commit. A later commit invalidates the approval. Non-blocking findings follow the follow-up rule: each is an issue. The M1 baseline is reviewed through the first M1 issue with the same record fields and approval rule.
6. **Scope.** The M1 scope and milestone are the boundary for this work. Adding, removing or deferring scope requires a maintainer decision recorded in an issue. The first M1 issue is where the maintainer and frontier reviewer finalise the initial scope, goals, CI/CD and small-model experiment ideas.
7. **Attribution.** AI-authored GitHub bodies follow Law 5. Attribution stays out of repository source and documentation.

Reason: an untracked follow-up or an approval without an exact commit loses scope and reviewability. The workflow keeps every change traceable to an issue, its labels, its evidence and one reviewed commit.

## Applying the laws

- Read this file and the guide before changing Rust or a Rust snippet.
- The agent-facing contract is the harness API: language idioms, snippets, contracts and validation requirements served by the engine. Do not treat this file or the review guide as that contract.
- A Rust review cites the guide's check ID and this file's law ID where applicable, and records the required outcome.
- AI-authored GitHub bodies follow Law 5, and implementation, test and tooling comments and names follow Law 6.
- Issues, labels, pull requests, gates and frontier review follow Law 7 and [docs/workflow.md](docs/workflow.md).
- Generated, migrated and AI-authored code is subject to the same laws as handwritten code.
- A law violation blocks publication or merge until it is fixed or explicitly approved by the maintainer.
- If a task cannot be completed lawfully, report why. Do not silence a check, weaken a validator, or edit this file.

## Changing the law

Only the repository maintainer may add, remove or change a law. Agents must not edit `AGENTS.md` unless directly instructed. A change names the law, the reason, and the validation or evidence it affects.

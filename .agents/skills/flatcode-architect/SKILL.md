---
name: flatcode-architect
description: Use when designing, generating, changing or verifying an application with Flatcode blueprints, handing a business rule to a coding agent, or choosing a standalone Flatcode component. For catalog development, use flatcode-author.
---

# Flatcode Architect

Read the full blueprint, existing application and acceptance conditions. Respect the requested scope. For a single assignment, go directly to its file and callers.

## Plan in business terms

Sketch the rule in pseudocode before choosing patterns. For example, “Keep the latest revision of each order, then exclude cancelled orders.” Filtering first could bring an old order back. Capture that case as an independent check.

Use `flatcode --help` for current commands, `flatcode apply --help` for a starter and `flatcode apply --capabilities` for supported designs. Map common designs to features, finer control to workflow steps and business decisions to named policies or contracts. Let Flatcode resolve dependencies. For a standalone component, pass the known ID to `flatcode get`. If you only know the engineering term, check the returned identity and assumptions before choosing a fresh file for `--out`. Give the next agent the resolved ID.

## Maintain a generated project

Run the smallest useful query from the generated root. If you know the rule, start with `show`. Use `map` for orientation, `find` for unfamiliar terms, `impact` for downstream callers and tests, and `issues` for changed files or unfinished starters. Stop once the answer is sufficient. Search silently and summarize once.

```sh
flatcode map
flatcode find eligibility
flatcode show ready_for_dispatch
flatcode impact ready_for_dispatch
flatcode issues
```

Use a returned path or `path:line` for ambiguous names. Compare applied intent with the actual source before editing. References are candidates from Rust syntax. Confirm aliases and method calls with the compiler or source. Only independent verification can establish that a rule passes.

## Find the work

Use `flatcode task` for editable assignments and `flatcode show` for generated calls. Pick a qualified name from the list. Append `--plan FILE` when the plan lives elsewhere.

With the dispatch starter saved as `blueprint.toml`, try these before generation.

```sh
flatcode task policy.ready_for_dispatch
flatcode show workflow.prepare_dispatch
flatcode apply blueprint.toml --out app --preview
```

The starter leaves eligibility open. Ask for the missing rule before implementing it. For a handoff, supply the full plan, owned file, signature, callers, expected behavior and a failure case. Keep the approved plan and acceptance checks independent.

When using a model trained only to select tools, give its lookup results to a coding model. For a small change, provide the imports, local module names and exact function signature. Ask for the body, then compile it in the real project. Include the compiler diagnostic and surrounding code in a repair request.

## Generate and verify

Review the preview. For authorized generation, omit `--preview`. Change the blueprint to update managed files. Preserve `.flatcode.json`, inherited checks and local edits. Implement business logic in application-owned files.

Run formatting, Clippy and tests in the trusted application. For executable contracts, run `flatcode verify approved/blueprint.toml --out app` against the independent copy. Summarize changed files, results and gaps once. Scaffold checks alone cannot establish business correctness.

Only in the experimental worker harness, follow its supplied command guide. Submit one proposal at a time. The trusted caller controls approval for writes and Cargo execution.

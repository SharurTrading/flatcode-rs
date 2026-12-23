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

For a change spanning several modules, start with `flatcode map`. Copy paths from the map into grouped reads. One unknown path stops the entire read.

From the generated root, ask for `context NAME` when investigating a rule. Use `find` with business terms or a quoted symptom if you lack a symbol. Follow a partial match with `context` to confirm the rule and callers. Pick the smallest useful query below, stop when you have the answer and summarize once.

```sh
flatcode map
flatcode find eligibility
flatcode find data.latest_by_key@0.1.0
flatcode context ready_for_dispatch
flatcode show ready_for_dispatch
flatcode read ready_for_dispatch
flatcode trace prepare_dispatch
flatcode impact ready_for_dispatch
flatcode tests ready_for_dispatch
flatcode evidence ready_for_dispatch
flatcode changes
flatcode issues
flatcode diagnose 'src/policies/ready_for_dispatch.rs:4:1'
```

Use an applied pin with `find` for exact generated uses. Inspect local and test candidates before editing. Feed the first line of a returned range to `read`. Use `trace` for inputs and `impact` for callers. Check the source lines in `context` first. If you need more, group the relevant implementations and tests in one `read NAME [NAME ...]` request. Use `changes` to compare with the scaffold, `issues` for unfinished work and `diagnose` for an existing error location. Use a returned path or `path:line` for ambiguous names. Compare applied intent with the actual source before editing. References are candidates from Rust syntax. Confirm aliases and method calls with the compiler or source. Only independent verification can establish that a rule passes.

For a known function skip discovery. The trusted harness can use `inspect_function(binary, root, name).repair_prompt(change, diagnostic=...)` for the source, related tests and diagnostic. Refresh the view after each edit. Use `view.regression_prompt(rule)` separately for additional project tests. Check that comments still describe the behavior.

For a focused fix in a trusted generated app, `flatcode edit NAME` prints a version followed by the application function. Keep the version in the harness with [inspect_function](../../../tools/tool_guard.py). Ask the coder for only the braced body and pipe it to `flatcode edit NAME VERSION`. If stale, read again and reassess. Use `flatcode read` for read-only requests. Run formatting, tests and strict Clippy separately. On failure include the full relevant compiler diagnostic with iterator types and suggestions. Preserve the working parts of the previous edit.

For a service returning a map of borrowed records, reuse the map across views. `agreed.values().copied()` yields borrowed records. Keep the collection borrowed when filtering or sorting.

If a feature description is ambiguous, `flatcode-dev search --modules --json --limit 6 "DESCRIPTION"` includes keyword alternatives. A non-null `selected` identifies the engine’s choice. An optional local selector can suggest one of the remaining candidates. Check the purpose and assumptions before using its ID.

## Find the work

Use `flatcode task` for editable assignments and `flatcode show` for generated calls. Pick a qualified name from the list. Append `--plan FILE` when the plan lives elsewhere.

With the dispatch starter saved as `blueprint.toml`, try these before generation.

```sh
flatcode task policy.ready_for_dispatch
flatcode show workflow.prepare_dispatch
flatcode apply blueprint.toml --out app --preview
```

The starter leaves eligibility open. Ask for the missing rule before implementing it. Keep the full plan with the architect and integrator. Give a worker one assignment, owned file, signature, applicable behavior and a public failure case. Request tests for the rule. Avoid handing a calculation worker the service integration.

When scheduled records need agreed rates, use [scheduled totals](../../../docs/design/architecture-model.md#scheduled-totals) if the ID spaces, units and saturation semantics match. Bind both output names and fields explicitly. The application supplies one calculation. The integrator handles errors from the generated method and tests blocked, disputed, declined and zero-rate cases. Keep the approved plan and acceptance checks independent.

When using a model trained only to select tools, give its lookup results to a coding model. For a small change, provide the imports, local module names and exact function signature. Ask for the body, then compile it in the real project. Include the compiler diagnostic and surrounding code in a repair request.

## Generate and verify

Declare public modules above all tables with `exports = ["credits"]`. Implement `src/credits.rs` and leave registration in `src/lib.rs` to Flatcode. For each business branch test near misses below, at and above thresholds. Include a realistic value well past any cap and assert the exact outcome.

Review the preview. For authorized generation, omit `--preview`. Change the blueprint to update managed files. Preserve `.flatcode.json`, inherited checks and local edits. Implement business logic in application-owned files.

Run formatting, Clippy and tests in the trusted application. For executable contracts, run `flatcode verify approved/blueprint.toml --out app` against the independent copy. Summarize changed files, results and gaps once. Scaffold checks alone cannot establish business correctness.

Only in the experimental worker harness, follow its supplied command guide. Submit one proposal at a time. The trusted caller controls approval for writes and Cargo execution.

---
name: flatcode-architect
description: Use when designing, generating, changing or verifying an application with Flatcode blueprints, handing a business rule to a coding agent, or choosing a standalone Flatcode component. For catalog development, use flatcode-author.
---

# Flatcode Architect

Read the assigned rule and acceptance conditions. For architecture decisions review the full plan. For a known task use the smallest relevant view first.

## Plan in business terms

Sketch the rule in pseudocode before choosing patterns. For example, “Keep the latest revision of each order, then exclude cancelled orders.” Filtering first could bring an old order back. Capture that case as an independent check.

Use `flatcode --help` for current commands, `flatcode apply --help` for a starter and `flatcode apply --capabilities` for supported designs. Map common designs to features, finer control to workflow steps and business decisions to named policies or contracts. Let Flatcode resolve dependencies. For a standalone component, pass the known ID to `flatcode get`. If you only know the engineering term, check the returned identity and assumptions before choosing a fresh file for `--out`. Give the next agent the resolved ID.

When using the [local specialist pool](../../../tools/specialists.py), keep one worker alive across assignments. Treat `defer` as a handoff to the architect. Retry only with new information. Check duplicate ties, conflict fallback, queue overflow and real prerequisites against the rule before accepting a pattern.

Before drafting a blueprint, pass the assignment briefs together to [design_context](../../../tools/module_choice.py). Start with [direct services](../../../examples/blueprints/direct.toml) for independent operations on in-memory records. Use workflows for shared work or a replaceable source. Skip helpers that require collecting data or making a second pass to replace simple arithmetic in an existing loop. Use `assignment_shortlists` when the design is already known. Give the architect each assignment’s offers once, including `evidence`. A passed catalog snapshot describes earlier checks on the component. Ignore stale results and verify the integrated app independently. Use `components` for approved pins and keep ordinary Rust for unmatched work. Pass the current plan on later rounds to skip installed patterns. A schedule needs real prerequisite IDs. Do not add dependency fields to model resource allocation.

For a single-record decision, use [modules](../../../docs/design/architecture-model.md#assign-a-business-rule). Choose examples independently, including ordinary near misses. Give each coder `flatcode task module.NAME --plan FILE`, starting with dependencies. Implement only the body in the assigned file. Keep the generated tests intact and check the real callers.

For a line-oriented app, [generate its console](../../../docs/design/architecture-model.md#generate-a-console-and-calculate-charges). Assign the session, leave main alone. Use `charge` for unit pricing. For stateful tests, ask the coder for input lines only and freeze replies with an independent reference before running the app.

For numeric console protocols, [declare commands and queries](../../../docs/design/architecture-model.md#wire-commands-to-handlers). Use tables for atomic updates, defaults for missing rows and views for simple reads. Use optional command guards for positive amounts, distinct arguments or unused keys. Leave other decisions in Rust, stated in one line each under `[rules]`. Before coding, name the stored field behind every condition and later calculation, and add any that are missing. A handler can only read rows by key, so “has no live stay” needs a flag or count. Declare scenarios independently. For each condition, refuse a request that fails only that condition, then read back the state. Try each limit exactly and one past. Test rounding with numbers that leave a remainder. Close the scenario gaps that `apply` lists before coding. Check expected replies against a reference or a fresh reading of the rules, because a model that writes them gets some wrong. For refunds and transfers, add a case where the final balance fits but adding the full amount first would not. Search the catalog for shared calculations such as rounding a product up, and list exact matches in `components`. Every assignment then shows their signatures, and `verify` names any that no application file mentions. Assign each remaining handler separately. Use its qualified function name with edit. Test exact balances and capacities with `threshold_cases` when the final command has a monotone success boundary.

For a new exported module fed by one applied workflow, use [workflow_handoff](../../../docs/design/architecture-model.md#hand-off-a-workflow-result). Pass the frozen architect blueprint as `plan=trusted_plan`. Put its starter in the untouched export in a disposable copy. Give the coder `step.prompt(rule)` for the business function alone. Review its body before `step.apply_approved(...)`, then format the module. With an approved `grouped_rates` contract (omit `reference`) or a frozen independent reference, use the [scenario pass](../../../tools/scenario_pass.py) so the fresh worker supplies only inputs. Check that each scenario reaches the claimed branch. Otherwise use `step.test_interface()` for the fresh regression pass. Review repaired test proposals again. Leave incorrect expectations to independent review. Confirm the worker uses the processed result without repeating selection or dispute checks.

For other new modules give the coder the task and the signatures it needs with [build_context](../../../tools/tool_guard.py). Library imports already use `crate::`. Check that the executable calls the library, each selected component has a real caller and test modules are registered once. Use `flatcode show NAME --plan FILE` for a specific binding. Inspect implementations only to resolve missing behavior or diagnose a failure.

## Delegate the work in sections

For anything beyond a few commands, divide the app into sections one engineer could own, such as accounts, bookings and fuel. Order them so each relies only on finished ones. For each section write down what it owns, what must stay true, what earlier sections provide and which refusals, exact limits and interactions its tests must cover. Build and test one section, review it, then start the next. Lay out the same groups under [`[sections]`](../../../docs/design/architecture-model.md#wire-commands-to-handlers) as an engineer would. Use one file for a small group and a folder such as `stays.booking` once a file would pass about 150 lines. Declare a calculation several files need under `[helpers]` and assign it before its callers. When only one file needs it, ask the coder for a private helper there.

### Hand off one working slice

Keep the full plan with the architect. Give the coder one behaviour, its edit target, the interfaces it needs and the observable result. Use `flatcode task` for the existing contract. For example, assign releasing a reservation and check both the available stock and the customer’s balance.

Keep one coding context for a whole section, so the coder remembers the helpers it wrote. Start a fresh one for the next section. Several coders can work at once on independent files. Do not give two coders the same file.

Write the tests yourself, before the code. Local models write good handlers but often get expected replies wrong.

1. Work out every reply with an independent calculation of the rules, such as a short script.
2. Try each command in every state its record can be in, not only the likely ones.
3. Confirm the new tests fail for the right reason, then assign the code. The coder gets the rule, the files and the failing tests, and never edits a test.
4. When the tests pass, break the code one line at a time in a copy. A change no test notices is a missing test, unless it has no visible effect.
5. Where totals must always agree, such as money paid in against money held, add a property test that sends random requests and checks them after each one. Include every write command. Set `test_libraries = ["bolero"]` if you want generated inputs and shorter failing cases.

One author can misread a rule in both the calculation and the tests, so have someone else confirm any ambiguous rule.

If a coder does write or repair tests, reread them each time. It can make a failing check pass by weakening it.

Return the change and check results to the architect, who runs the independent scenarios and earlier regression tests before assigning dependent work. Route a missing interface back to the architect. After an action finishes something, have the tests try the next step, such as a second order once the first closes. A single model can play every role in separate contexts.

For a change request, write only the new or replaced entries, combine them with `flatcode merge PLAN CHANGE` and assign the commands whose rules or stored fields changed.

## Maintain a generated project

For trusted builds use [cargo_feedback](../../../tools/cargo_feedback.py) to run locked offline tests or strict Clippy. Give the worker the focused failure first. Verify the suggested target against the rule and rerun the original checks after approval. Keep the full log for other failures.

For known targets skip discovery. The trusted harness keeps the versions and approves each edit.

- Rule and tests together — `inspect_change(binary, root, name, path).prompt(change)` supplies the function, local constants, helper signatures and test names. Prefer a braced body and new tests. A single fenced Rust block or a matching whole function is also accepted for the replacement. The integrator uses `split_change(answer)` and reviews each part before applying either.
- Test only — `inspect_tests(binary, root, path)` for additions. For a single Cargo failure in the assigned file, use `inspect_failed_test(binary, root, path, output)` to open just that case. Once the integrator confirms the test is wrong, `repair_failed_test` can request just the body, require independent approval and rerun the full check. Report a failed recheck. Check the expected answer independently against the rule. Never adjust acceptance checks.
- Code only — `inspect_function(binary, root, name).repair_prompt(change, diagnostic=...)`. Include the relevant compiler diagnostic. Preserve working behavior.

Refresh stale views. Check that the original cases remain and run formatting, strict Clippy and tests on the trusted app. See [editor commands](../../../docs/design/architecture-model.md#navigate-a-generated-project).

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

For a service returning a map of borrowed records, reuse the map across views. `agreed.values().copied()` yields borrowed records. Keep the collection borrowed when filtering or sorting. In tests, own the input rows in the test and call the actual service on `&rows`. Exercise the service and business rule together, including a later revision that changes eligibility. Never leak test data to satisfy a lifetime.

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

For a line-based CLI, agree on independent examples before implementation. Use [portable checks](../../../docs/design/architecture-model.md#portable-command-line-checks) for latest-record selection or capped totals even when the model writes the calculation itself. Preserve the examples separately from the implementation and keep hidden acceptance cases independent.

When a command can fail after touching a few records in a large hash map, consider `storage.sparse_transaction@0.1.0`. Stage edits with independent value copies, check every condition before committing and test rejection after the first edit. Prefer a direct update when all checks can finish before mutation. Disk writes need a separate recovery plan.

For capped sums by key use `data.saturating_totals@0.1.0` after resolving disputes and exclusions. For greedy allocation use `data.best_fit_pool@0.1.0` with a fixed capacity snapshot and reset between rounds. Keep eligibility in the application.

```sh
flatcode get saturating_totals
flatcode get best_fit_pool
flatcode get sparse_transaction
```

Declare public modules above all tables with `exports = ["credits"]`. Implement `src/credits.rs` and leave registration in `src/lib.rs` to Flatcode. For each business branch test near misses below, at and above thresholds. Include a realistic value well past any cap and assert the exact outcome.

Review the preview. For authorized generation, omit `--preview`. Change the blueprint to update managed files. Preserve `.flatcode.json`, inherited checks and local edits. Implement business logic in application-owned files.

After integration, give a fresh test writer only the approved rules and callable interface. Keep source, earlier answers and independent checks private. Have a separate reviewer derive expected results from the rules. Check ordering with multiple items beyond a cutoff. Use the [regression pass](../../../tools/regression_pass.py) to append approved cases to application-owned `tests.rs` or one inline `#[cfg(test)] mod tests`. Confirm every new case actually ran.

When independently witnessed faults are available, run [test selection](../../../tools/regression_selection.py) on the original project with the approved additions. Preserve important contract cases with `required`. Review the selected source and missed faults before adopting it. Never prune existing tests or treat coverage of sampled faults as proof.

Run formatting, Clippy and tests in the trusted application. For executable contracts, run `flatcode verify approved/blueprint.toml --out app` against the independent copy. Summarize changed files, results and gaps once. Scaffold checks alone cannot establish business correctness.

Only in the experimental worker harness, follow its supplied command guide. Submit one proposal at a time. The trusted caller controls approval for writes and Cargo execution.

---
name: flatcode-architect
description: Use when designing, generating, changing or verifying an application with Flatcode blueprints, handing a business rule to a coding agent, or choosing a standalone Flatcode component. For writing an assigned function, use flatcode-coder. For catalog development, use flatcode-author.
---

# Flatcode Architect

You own the design, the tests and the review. A [coder](../flatcode-coder/SKILL.md) fills in the functions you assign.

| You need | Start with |
| --- | --- |
| An app that takes commands and changes records | [Design a command app](#design-a-command-app) and the [tool shed example](../../../examples/toolshed/blueprint.toml) |
| Lookups, latest revisions, search or scheduling over records in memory | [Services and workflows](#services-and-workflows) |
| One decision about one record | [Modules](../../../docs/design/architecture-model.md#assign-a-business-rule) |
| One tested component | `flatcode get ID` |

Every command explains itself with `--help`. `flatcode apply --capabilities` lists the blueprint vocabulary.

## Design a command app

1. **Sketch each rule in pseudocode.** “Keep the latest revision of each order, then exclude cancelled orders” matters, because filtering first could bring an old order back.
2. **Choose the records.** Name the stored field behind every condition and later calculation. A handler can only read rows by key, so “has no live stay” needs a flag or count.
3. **Declare `[tables]`, `[commands]` and `[queries]`.** Rows change together or not at all. Use `[views]` for simple reads, `[defaults]` for missing rows and `[guards]` for positive amounts, distinct arguments and unused keys.
4. **State every other decision in `[rules]`.** One line each, including what to refuse. The coder sees this line and little else.
5. **Search the catalog for shared calculations**, such as rounding a product up. List exact matches in `components`. Assignments then show how to call them, and `verify` names any the app never mentions.
6. **Lay out the files**, then write the tests, both below.
7. **Preview, then generate.** `apply` names commands without a rule and commands your scenarios never show accepted or refused. Close both lists before assigning code.

## Lay it out like a repository

Group commands as an engineer would, by what they own.

```toml
[sections]
accounts = ["pay_in"]               # src/accounts.rs
shed.stock = ["add", "quote"]       # src/shed/stock.rs
shed.loans = ["lend", "take_back"]  # src/shed/loans.rs
shed.fees = ["late_fee"]            # src/shed/fees.rs

[helpers]
late_fee = "(tool: &Tool, days: u64) -> Option<u64>"
```

- **Files and folders.** Use one file for a small group. Move to a folder once a file would pass about 150 lines. Folders can nest.
- **Exports.** Flatcode writes each `mod.rs` with declarations and exports only, and `lib.rs` with module declarations. Never put code there.
- **Shared functions.** Declare a calculation several files need under `[helpers]`, list it in a section and give it a rule. Files in its folder or below can call it. Assign it before its callers. When only one file needs it, let the coder add a private function.
- **Tests.** Scenarios land in `tests/scenarios/` in the same folders as the code. Your own test files go beside that folder.
- **Regrouping.** Change `[sections]` and apply again. Finished functions move with their comments and imports.

## Write the tests

Write them yourself, before the code. Local models write good handlers but often get expected replies wrong.

| Check | Use it for |
| --- | --- |
| `[scenarios]` | Every rule, refusal and exact limit |
| Bolero property test | Facts that must hold after any sequence, such as money paid in matching money held, and calculations over a wide range |
| Catalog component with a proof | Arithmetic someone has already proved. The proof covers the component, not your app. |

1. Work out every reply with an independent calculation of the rules, such as a short script.
2. For each condition, refuse a request that fails only that condition, then read back the state.
3. Try each limit exactly and one past. Test rounding with numbers that leave a remainder. For refunds and transfers, include a final balance that fits when adding the full amount first would not.
4. Try each command in every state its record can be in. After something finishes, try the next step, such as a second loan once the first is returned.
5. Confirm the new tests fail for the right reason, then assign the code.
6. When they pass, break the code one line at a time in a copy. A change no test notices is a missing test, unless it has no visible effect.

**Property tests.** Set `test_libraries = ["bolero"]` above the tables and add a file such as `tests/invariants.rs`. The [tool shed test](../../../examples/toolshed/invariants.rs) sends random requests and checks the money after each one. Include every write command. Keep the numbers small so that requests meet the same records. Fix the number of iterations. Bolero never becomes a dependency of the app itself. It needs [one download](../../../docs/design/architecture-model.md#wire-commands-to-handlers).

**Waiting code.** For retries, timeouts and shutdown, add `"tokio"` to `test_libraries` and pause the clock in each test. Never test with a real sleep. Check what happens to work that is queued, running and waiting to retry when the app drains, aborts or is dropped.

One author can misread a rule in both the calculation and the tests, so have someone else confirm any ambiguous rule.

## Delegate the work in sections

Build and test one section, review it, then start the next. Order them so each relies only on finished ones. For each section write down what it owns, what must stay true, what earlier sections provide and which refusals, limits and interactions its tests cover.

- Choose signatures that leave no impossible case. If a coder has to fill one, it will crash, wait forever or invent a value. For example, accept `FnOnce` when a function is called once.
- Local Muse can write borrowing, traits, threads and `async` when you supply the types, signatures and tests. Read every line that locks, waits, retries or shuts down, because [tests missed those mistakes](../../../docs/design/evaluation.md#what-muse-can-write).
- Give the coder one section at a time with `flatcode task NAME`, its failing tests and any file it must read. Keep the full plan with you.
- Keep one coding context for a whole section, so the coder remembers the helpers it wrote. Start a fresh one for the next.
- Several coders can work at once on independent files. Never give two coders the same file.
- The coder never edits a test. If one does write or repair tests, reread them each time, because it can make a failing check pass by weakening it.
- Read the finished code. Look for checks that can never fail, unused lines and calculations that repeat a shared function.
- Use local Muse only when the user asks for it.

A single model can play every role in separate contexts.

## Change an app

Write only the new or replaced entries. To drop entries, list them at the top of the change.

```toml
remove = ["scenarios.old_limit"]
```

```sh
flatcode merge blueprint.toml change.toml > next.toml
flatcode apply next.toml --out app --preview
```

Check what was replaced and removed, then apply. Assign the commands whose rules or stored fields changed, and rerun every earlier test. Applying an unchanged plan with a newer Flatcode also updates the generated files.

## Services and workflows

Let Flatcode resolve dependencies. Start with [direct services](../../../examples/blueprints/direct.toml) for independent operations on records in memory. Map common designs to features, finer control to workflow steps and business decisions to named policies or contracts. For a standalone component, pass the known ID to `flatcode get`. If you only know the engineering term, check the returned identity and assumptions before choosing a fresh file for `--out`.

Before drafting a blueprint, pass the assignment briefs together to [design_context](../../../tools/module_choice.py). Use workflows for shared work or a replaceable source. Skip helpers that require collecting data or making a second pass to replace simple arithmetic in an existing loop. Use `assignment_shortlists` when the design is already known. Give the architect each assignment’s offers once, including `evidence`. A passed catalog snapshot describes earlier checks on the component. Ignore stale results and verify the integrated app independently. Use `components` for approved pins and keep ordinary Rust for unmatched work. Pass the current plan on later rounds to skip installed patterns. A schedule needs real prerequisite IDs. Do not add dependency fields to model resource allocation.

When using the [local specialist pool](../../../tools/specialists.py), keep one worker alive across assignments. Treat `defer` as a handoff to the architect. Retry only with new information. Check duplicate ties, conflict fallback, queue overflow and real prerequisites against the rule before accepting a pattern.

For a single-record decision, use [modules](../../../docs/design/architecture-model.md#assign-a-business-rule). Choose examples independently, including ordinary near misses. Give each coder `flatcode task module.NAME --plan FILE`, starting with dependencies. Implement only the body in the assigned file. Keep the generated tests intact and check the real callers.

For a new exported module fed by one applied workflow, use [workflow_handoff](../../../docs/design/architecture-model.md#hand-off-a-workflow-result). Pass the frozen architect blueprint as `plan=trusted_plan`. Put its starter in the untouched export in a disposable copy. Give the coder `step.prompt(rule)` for the business function alone. Review its body before `step.apply_approved(...)`, then format the module. With an approved `grouped_rates` contract (omit `reference`) or a frozen independent reference, use the [scenario pass](../../../tools/scenario_pass.py) so the fresh worker supplies only inputs. Check that each scenario reaches the claimed branch. Otherwise use `step.test_interface()` for the fresh regression pass. Review repaired test proposals again. Leave incorrect expectations to independent review. Confirm the worker uses the processed result without repeating selection or dispute checks.

For other new modules give the coder the task and the signatures it needs with [build_context](../../../tools/tool_guard.py). Library imports already use `crate::`. Check that the executable calls the library, each selected component has a real caller and test modules are registered once. Use `flatcode show NAME --plan FILE` for a specific binding. Inspect implementations only to resolve missing behavior or diagnose a failure.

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

To test a line-based CLI that Flatcode did not generate, agree on independent examples before implementation. Use [portable checks](../../../docs/design/architecture-model.md#portable-command-line-checks) for latest-record selection or capped totals even when the model writes the calculation itself. Preserve the examples separately from the implementation and keep hidden acceptance cases independent.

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

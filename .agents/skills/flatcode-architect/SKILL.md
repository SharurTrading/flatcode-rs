---
name: flatcode-architect
description: Use when designing, generating, changing or verifying an application with Flatcode blueprints, handing a business rule to a coding agent, or choosing a standalone Flatcode component. For writing an assigned function, use flatcode-coder. For catalog development, use flatcode-author.
---

# Flatcode Architect

You own the design, the tests and the review. A [coder](../flatcode-coder/SKILL.md) fills in the functions you assign.

Start from the [tool shed example](../../../examples/toolshed/blueprint.toml). `flatcode apply --capabilities` lists the blueprint vocabulary, and every command has `--help`. The [reference](../../../docs/design/architecture-model.md) covers the rest.

For a library, list public modules in `exports` and leave out `console`. Flatcode then adds no `main.rs`, and `verify` runs your own tests.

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
4. Send unknown and missing values, and check they are refused. A default in their place looks like success. Write down the facts that must always hold, such as “held money equals open loans”, and test them after every step. Where a broken fact can be set up, test that it is reported and that nothing was saved.
5. Try each command in every state its record can be in. After something finishes, try the next step, such as a second loan once the first is returned.
6. Confirm the new tests fail for the right reason, then assign the code.
7. When they pass, break the code one line at a time in a copy. A change no test notices is a missing test, unless it has no visible effect.

**Property tests.** Set `test_libraries = ["bolero"]` above the tables and add a file such as `tests/invariants.rs`. The [tool shed test](../../../examples/toolshed/invariants.rs) sends random requests and checks the money after each one. Include every write command. Keep the numbers small so that requests meet the same records. Fix the number of iterations. Bolero never becomes a dependency of the app itself. It needs [one download](../../../docs/design/architecture-model.md#wire-commands-to-handlers).

**Waiting code.** Set `libraries = ["tokio"]` when the app needs it. For retries, timeouts and shutdown, also add `"tokio"` to `test_libraries` and pause the clock in each test. Never test with a real sleep. Check what happens to work that is queued, running and waiting to retry when the app drains, aborts or is dropped. Then read the code for these, which tests rarely catch.

- Adding a very long wait to `Instant::now()` panics. Use `checked_add`.
- A loop that sleeps until work is due spins when the work is overdue but every worker is busy.
- A timeout drops its future halfway, but a spawned task keeps running. Abort what you spawned.
- Name who joins each task and who drops the last sender. Blocking calls stall every task on the thread.

One author can misread a rule in both the calculation and the tests, so have someone else confirm any ambiguous rule.

## Delegate the work in sections

Build and test one section, review it, then start the next. Order them so each relies only on finished ones. For each section write down what it owns, what must stay true, what earlier sections provide and which refusals, limits and interactions its tests cover.

- Choose signatures that leave no impossible case. If a coder has to fill one, it will crash, wait forever or invent a value. For example, accept `FnOnce` when a function is called once.
- Give each state its own enum variant holding only its data, instead of flags or a magic number.
- An impossible case is never permission to invent a value or drop the work. If types cannot rule it out, return `Result` with a named error, and have the caller handle it. `None` is right only when absence or refusal is a normal outcome.
- Local Muse can write borrowing, traits, threads and `async` when you supply the types, signatures and tests. Read every line that locks, waits, retries or shuts down, because [tests missed those mistakes](../../../docs/design/evaluation.md#what-muse-can-write).
- Give the coder one section at a time with `flatcode task NAME`, its failing tests and any file it must read. Keep the full plan with you.
- Give every assignment its feature name. The coder remembers its work on that feature, including the helpers it wrote, and starts empty on the next one.
- Several coders can work at once on independent files. Never give two coders the same file.
- Use two local coders at once. Before allowing more with `at_once`, check free memory. Do not run builds or large test suites while they work on a machine that is short of it.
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

For lookups, latest revisions, search or scheduling over records in memory, let Flatcode generate the services and name each business decision as a policy. This starter leaves one decision open, so ask for the rule before assigning it.

```sh
flatcode apply --help > blueprint.toml
flatcode apply blueprint.toml --out app --preview
flatcode task policy.ready_for_dispatch
flatcode show workflow.prepare_dispatch
```

## Reuse a component

`flatcode get` prints one with its tests. Check its assumptions before using it.

```sh
flatcode get saturating_totals
flatcode get best_fit_pool
flatcode get sparse_transaction
```

## Find your way around a generated app

Run these in the app and use the smallest one that answers the question.

```sh
flatcode map
flatcode find eligibility
flatcode context ready_for_dispatch
flatcode show ready_for_dispatch
flatcode impact ready_for_dispatch
flatcode issues
```

`issues` lists unfinished work, and `changes` compares the app with what Flatcode generated.

## Finish

Keep the blueprint outside the app and run `flatcode verify blueprint.toml --out app`. Never edit managed files, `.flatcode.json` or a check to make it pass. Report the files changed, the results and what no test covers.

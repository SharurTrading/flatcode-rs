# Architecture model

> How Flatcode records intended architecture, gives meaningful entities identity and ownership, enforces constraints, and reconciles design with real source.

The [dispatch blueprint](../../examples/blueprints/dispatch.toml) is the working Rust example for [#4](https://github.com/SharurTrading/flatcode-rs/issues/4). Use `flatcode task` to locate application-owned work and `flatcode show` to inspect generated interfaces before writing code. The longer design below describes the broader architecture model.

## Start with the smallest design

For independent operations on records already in memory, [declare services directly](../../examples/blueprints/direct.toml). The caller owns the records and calls `meters::services::current_readings(&rows)`. The generated library includes the records, selection logic, tests and benchmark. It needs no ports, adapters or workflow result types. Test with local rows so borrowed results live only as long as their inputs.

Use a workflow when several results share intermediate work or a replaceable source matters. For a simple running total, prefer adding in the existing loop over collecting a second copy of every value. [Design suggestions](../../tools/module_choice.py) leave that choice to the architect.

## Blueprint vocabulary

Start with `project = "dispatch"` and `architecture = "onion"`. Use PascalCase for types and snake_case for other names. A record is a table such as `[records.WorkOrder]`. Its fields take `text`, `u64`, `bool` or `ids` (a list of unsigned 64-bit IDs).

Run `flatcode apply --capabilities` for the [JSON vocabulary](../../src/interfaces/blueprint.json). A missing key defaults to the field `id`. Revision-based patterns default to `revision`. Both fields must be `u64`. Supply explicit names when your record uses other terms.

### Features

A feature expands into a workflow and named services. The [purchase order example](../../examples/blueprints/orders.toml) also combines two generated services in a separate workflow so both views share one snapshot.

| Declaration | Expansion |
| --- | --- |
| `[features.orders]` with `architecture = "repository"` | `current_orders` indexes the first row per ID. |
| `architecture = "versioned_repository"` | `current_orders` selects the latest revision per ID. Add `history` for `orders_history` or `change_tracking` for `orders_changes`. The latter builds history internally. |
| Either repository with `capabilities = ["search"]` | `search_orders` indexes the selected rows using the named `text` fields. Pagination is included. A repository policy filters search only. |
| `[features.dispatch]` with `architecture = "dependency_scheduler"` and `from = "orders.current"` | `schedule_dispatch` shares the repository port. Set `requires` unless exactly one of `prerequisites` and `dependencies` is an `ids` field. Its optional policy runs after selection. |

For `PurchaseOrder`, the default port is `PurchaseOrderRepository` and result types are `PurchaseOrderView` and `PurchaseOrderPlan`. Override `source` on a repository and `result` on either feature. All services share one namespace. The caller supplies snapshots, including past revisions. These features provide no persistence or audit trail.

### Workflows and services

Use an explicit workflow to control individual service names and result fields. Choose a read port (`source`), a result type (`result`), a declared `record` and its `u64` identity field (`key`). Give each step a project-wide business name. Each step inherits the workflow record and key.

```toml
[workflows.review_receipts]
source = "DeliveryRegister"
result = "ReceivingReport"
record = "Delivery"
key = "delivery_id"

steps.reconcile_deliveries = { pattern = "consensus", revision = "revision", agree = ["grower", "crates", "accepted"] }
```

This is the grouped equivalent of the [standalone service declaration](../../examples/blueprints/receiving.toml). Both forms use the same service bindings, generated files and validation.

| Decision | Rule |
| --- | --- |
| Which records enter each step? | By default each step reads the original snapshot. Search and schedule can use `from` to read a named `latest` or `lookup` selection. Declaration order has no effect. |
| Which fields appear on the result? | Omit `outputs` to return all steps in name order. An explicit nonempty list selects local steps in the given order. An omitted step must feed a returned step. |
| How do workflows share logic? | A workflow without steps lists existing services on one record type in `outputs`. The services can come from another workflow or top-level `[services.name]` tables. Each workflow call reads one snapshot and computes each shared selection once. |
| What does the architect still decide? | Names, types, patterns, dependencies, agreement fields, policies and result boundaries. Flatcode supplies the port, memory adapter, wiring and checks. The application implements policies and combines results across record types. |

In the [fulfillment example](../../examples/blueprints/fulfillment.toml), dispatch and inquiry both use `find_orders`. Only the narrower search and scheduler apply `ready_to_ship`. The application decides how to combine the dispatch plan with the separate freight review.

Standalone services declare `record` and optionally `key`. A service with `from` inherits both from its input. A step and a standalone service cannot claim the same name. The earlier workflow field `services` remains an alias for `outputs`. Use only one.

| Pattern | Additional fields | Business contract |
| --- | --- | --- |
| `lookup` | None | First row per ID, in ID order. |
| `history` | Optional `revision` | Group supplied rows per ID, oldest first. Keep the first row on revision ties. |
| `changes` | `from` names a history service | Pairs of adjacent observed revisions, even across gaps. Never crosses IDs. |
| `latest` | `revision` names a u64 field | Greatest revision per key in key order. First row wins ties. |
| `consensus` | `revision` and `agree` list of fields | [Quarantine keys with conflicting latest payloads](../../examples/blueprints/receiving.toml). Returns winners and disputed IDs. Use a different design if you need every disputed row. |
| `search` | `text` lists text fields | Build a ranked any-word index with zero-based pages. Blank queries browse by ID. |
| `schedule` | `requires` names an ids field | Plan healthy records in waves. Report missing prerequisites and cycle members per blocked record. |

Search returns a read-only `SearchResults` that borrows the original records. Keep the source alive while using `.page(query, page, size)` or `.get(id)`. Each search builds its own term postings. When migrating from owned indexes, mutate the source and rebuild the view.

Search and schedule take an optional `policy` name. A matching `[policies.name]` can specify the record in `input`, `returns = "bool"` and one line of `intent`. Intent documents the rule and travels with the bindings. It never executes as code. The function takes one borrowed record and returns a boolean. Selection runs before the policy. Without a selector, the last eligible row wins for repeated IDs. A policy that excludes a prerequisite leaves dependent work blocked. On success, `plan.blocked` lists missing inputs and cycle members. If 1 and 2 need each other, 3 and 4 need each other and 2 also needs 3, the causes for 1 are all four IDs. The causes for 3 are only 3 and 4. An error means the remaining graph still failed planning after blocked records were removed.

- `[factories.name]` takes `pattern = "bounded_queue"`, a `record` and a positive `capacity`. The queue returns an unaccepted item to its caller when full.
- Optionally set top-level `components = ["data.page_range@0.1.0"]` for exact catalog bindings outside these recipes. The compiler resolves their dependencies and tests once. Command assignments show each one’s import, signature and assumptions. Calling it remains application work, and `verify` names any that no application file mentions. A mention does not prove the call is right, so review it. External crates need a populated local Cargo cache.

## Applying a blueprint

Updates trace changed helpers through services to the affected workflows and policies. A manifest, lockfile or toolchain change flags every workflow. Handwritten edits remain outside this analysis. Test the application independently, including after a policy change.

By default, apply checks the scaffold afresh. On Linux and macOS, `--reuse` opts into a trusted per-user cache. Use it on the first run to populate the cache. A hit requires the same staged files, starter policies, dependencies, tool profile, catalog fingerprints and required cases. A change invalidates the whole scaffold result. A hit reports earlier passes separately from fresh execution. The cache covers neither application code nor proof execution. Preview never reads or writes these receipts.

Run `flatcode apply blueprint.toml --out .` in a trusted project directory. Add `--preview` to list changes without writing the project or running tests. Both modes parse the same design and format a temporary crate. Preview and the first apply print the workflow call, result fields, shared inputs and policy paths. Later applies summarize changes and point to the current guide in `src/lib.rs`. Unsupported names, incompatible wiring and unknown fields fail before delivery.

| Owner | Files | Update behavior |
| --- | --- | --- |
| Architect | Blueprint | Edit and reapply with the same compiler version for reproducible output. |
| Application | `src/main.rs`, `src/policies/<name>.rs`, `.gitignore` and additional files | Starter files are created once. Keep or retire them yourself. Write acceptance tests separately. |
| Compiler | Cargo manifest and lock, toolchain, library root, module declarations, generated layers, patterns, binding tests, workloads and available proof inputs | Update or remove only tracked files with matching prior hashes. Missing or edited managed files and untracked collisions block the operation. |

Declare public application modules with top-level `exports = ["credits"]`. Flatcode creates `src/credits.rs` once and manages the declaration in `src/lib.rs`. Choose a fresh name. An untracked file, competing `src/credits/mod.rs` or missing previously registered implementation blocks delivery. Removing an export leaves the application file on disk.

An optional `[contracts.credits]` assigns the same file. Use `crate::domain` inside the library and call `parcel_desk::credits` from the binary and independent checks for a project named `parcel_desk`. Avoid a second `mod credits;` in the binary. Scheduled totals already have their own wiring.

Commit the blueprint, project and ownership ledger together. The ledger records managed content hashes, starter paths and the applied design outline. It assumes a trusted checkout. Changes use a directory lock, per-file replacement and best-effort rollback. A crash can interrupt a multi-file update. Review the Git diff before committing. Restore a modified managed file only after moving any desired edits into application code.

Apply checks formatting, Clippy, inherited cases, generated bindings and doctests in an isolated build of the scaffold with starter policies. The destination's code is never executed by the generator. Run the consuming project's tests after changes, especially after a rename or record change. Policy binding checks cover empty input and compare one synthetic record with the policy’s own answer. Test the business decision independently with real examples. Benchmarks time supported services with fixed inputs. Proof sources and timings do not establish verification.

## Assign a business rule

Use `modules` when one record goes in and a `bool`, `u64`, `text` or `ids` value comes out. Give each function a business name, a responsibility and at least one example with all input fields. The [warehouse blueprint](../../examples/blueprints/warehouse.toml) includes two related rules.

```toml
[modules.can_reserve]
responsibility = "Accept a positive request only when the full quantity is available."
input = "Reservation"
output = "bool"

[modules.can_reserve.examples.partial_shortage]
given = { id = 1, revision = 1, available = 3, requested = 4 }
expected = false
```

Optional `uses = ["module.can_reserve", "service.current_reservations"]` on a dependent rule supplies its collaborators to the coder and index. Flatcode checks names and cycles. Review the actual calls separately. Each module is already public, so omit its name from `exports` and `contracts`.

```sh
flatcode apply examples/blueprints/warehouse.toml --out warehouse
flatcode task module.can_reserve --plan examples/blueprints/warehouse.toml
flatcode task module.remaining_stock --plan examples/blueprints/warehouse.toml
```

Implement each body in its assigned file. The generated tests initially fail on unfinished functions. From the application, run `cargo test --test flatcode_modules`. From the checkout, run `flatcode verify examples/blueprints/warehouse.toml --out warehouse`. These examples need no separate checks directory. Other contracts still require their independent checks.

Reapplying updates the protected interfaces and tests while preserving edited files. If the input or output changes, adapt the function signature and rerun verification. Scaffold checks alone leave application examples unchecked.

## Generate a console and calculate charges

The [lending example](../../examples/blueprints/lending.toml) uses top-level `console = "desk"` and includes `desk` in `exports`. Flatcode writes the stdin loop once. Implement `Session::open` and `execute` in `src/desk.rs`. Each input line gets one reply. Apply and verify reject changes to this entry point. Choose the console when starting a project.

For a numeric rule, add `charge = { quantity = "days", unit_price = "daily_cents", fee = 25, waive_if = "member" }` to the module and supply only `given` in each example. The expected total is quantity times price, plus the optional fee once for positive quantities unless waived, capped at the largest u64. An explicit conflicting answer stops generation.

For stateful interactions, the [console scenario helper](../../tools/console_scenarios.py) takes command lists from a coder and a separate trusted reference callable from the architect. Use `freeze(sessions, reference)` with fresh reference state per scenario. Save the returned pairs for review. Then `replay(binary, scenario)` checks each reply, restarting the trusted executable between sessions in one temporary directory. These are supplemental checks.

### Wire commands to handlers

With a console, declare writes and reads as in the [freight blueprint](../../examples/blueprints/freight.toml).

```toml
[commands]
receive = ["depot", "sku", "units"]

[queries]
shelf = ["depot", "sku"]
```

`RECEIVE 1 2 3` calls the new handler in `src/receive.rs` with mutable session access. Return true for success and leave state unchanged on rejection. Queries borrow the session and return one line. The generated dispatcher checks uppercase names, argument counts and unsigned decimal u64 values before calling any handler. The default session replies OK or ERR for writes. Use `flatcode task module.receive` and `flatcode edit receive::receive` to avoid ambiguity with service methods. A command named after a Rust keyword keeps its console name. `MOVE` calls `move_` in `src/move_.rs`. An argument named after a table key gains `_id`, so `berth` arrives as `berth_id` and leaves `berth` free for the row.

When one operation updates several records, declare [tables in the blueprint](../../examples/toolshed/blueprint.toml). Each table uses one or two unsigned keys. Flatcode owns the session. Handlers receive a temporary set of changes. A getter returns an owned row or `None`. A setter stages a row and returns `()`. Return `Some(())` to publish all changes together. Return `None` or use `?` on a failed calculation to discard them. This covers in-memory rejection. Disk recovery still belongs to the app.

Use optional guards for rules the dispatcher can check before calling a write handler.

```toml
[guards]
send = { positive = "units", distinct = ["source", "destination"], unused = "transfer" }
```

This rejects zero units, matching endpoints and an existing transfer key. The table keys must match command arguments by name. `flatcode task send` lists the checks already done. Keep calculations and decisions that need other records in the handler. Write independent scenarios for both accepted and rejected requests.

Use `[defaults.RecordName]` for the complete initial row, with `"max"` for the largest u64. Use `[views]` for queries that print selected unsigned fields in order or a fixed reply for a missing row. Query arguments must match the table keys. Assign only the remaining handlers to the coder.

State each decision in one line under `[rules]`. `flatcode task send` then shows the rule above the available calls, so the coder needs no other file.

```toml
[rules]
send = "Move free units to another depot. Refuse more than its remaining capacity."
```

Name the module each command belongs in under `[sections]`. A list is a file and a dotted name is a folder, to any depth. A command left out gets a file of its own.

```toml
[sections]
accounts = ["deposit", "withdraw"]
stays.booking = ["book", "extend"]
stays.departure = ["leave", "cancel"]
stays.pricing = ["stay_price"]

[helpers]
stay_price = "(days: u64, rate: u64) -> Option<u64>"
```

```text
src/lib.rs             module declarations
src/accounts.rs
src/commands/          generated session, tables and dispatch
src/stays/mod.rs       declarations and exports, kept up to date
src/stays/booking.rs
src/stays/departure.rs
src/stays/pricing.rs
```

**Shared functions.** Declare a calculation that several files need under `[helpers]` and list it in a section. Functions in the same folder, or below it, can call it. A signature can use the app’s own records, such as `(hire: &mut Hire) -> Option<()>`. Give it a line in `[rules]` and assign it first with `flatcode task stay_price`. The commands that can call it then show its signature.

**Helpers for one file.** A coder may return a whole function with new private helpers, constants or imports. Flatcode adds them to that file and lists the helpers in its next assignment.

**Regrouping.** Change `[sections]` and apply again. Finished functions move with their comments and the imports they need, and new commands arrive as starters. A private helper follows the only file that uses it. When two files need it, `apply` stops and asks for it under `[helpers]`. It then moves the function, makes it `pub(super)` and adds the imports. Compile and run `flatcode verify` afterwards, because `apply` does not check application code.

In `[scenarios]`, give each business rule a sequence of input and expected reply pairs. Each sequence starts with an empty session. Include a read after a rejected write to catch partial updates. Keep the blueprint outside the app and run `flatcode verify PLAN --out APP` after implementation.

Scenarios become tests that mirror `src`. Each goes in the file for the last command it runs, so an example ending in `LEAVE` sits in `tests/scenarios/stays/departure.rs`. Examples that run no command stay in `main.rs`. Run one module’s tests with `cargo test --test scenarios stays::departure`. Flatcode owns these files, so put your own tests beside the `scenarios` folder.

**Property tests.** Set `test_libraries = ["bolero"]` above the tables to let those tests use [Bolero](https://github.com/camshaft/bolero). The [tool shed’s test](../../examples/toolshed/invariants.rs) sends random requests and checks that no money appears or vanishes. Flatcode pins the version that checks its own catalog and adds it only as a development dependency. It works offline, so download it once from this checkout with `cargo fetch --locked --manifest-path validation/Cargo.toml`.

**Tests of waiting code.** Set `libraries = ["tokio"]` for an app that waits, unless it already uses a `runtime` component. Add `"tokio"` to `test_libraries` so its tests can start with `#[tokio::test(start_paused = true)]`. Timeouts and retries then run at once and give the same result every time.

**Libraries.** A plan with `exports` and no `console`, services or workflows is a library. It needs no component and gets no `main.rs`. If the plan has no examples or contracts, `verify` runs the tests in `tests/` and says they are the application’s own, so review them too. It refuses a library with no tests.

**Code that must not crash, hang or hide a failure.** These rules cover the app’s own code outside tests.

| Refused | Instead |
| --- | --- |
| `unwrap`, `expect`, `panic!`, `assert!`, `unreachable!`, `exit`, `abort`, unchecked indexing, `split_at` | Return `None` or an error |
| `unwrap_or` and `unwrap_or_default` on a `Result` | Return the error, or write out the case the rule allows |
| `unwrap_or_default` on an `Option`, unless the plan has `[defaults]` | Refuse, or name the value |
| `_ =>` when matching an enum | Name every variant |
| Unchecked arithmetic, `sum`, `pow` and `as` casts that can lose data | `checked_add`, `try_fold`, `try_from` |
| A lock held for a whole `match` or `while let` | Take the value out first |
| A loop that never ends, leftover `todo!` and any `allow` or `expect` attribute | Finish or fix the code |

The rules live in the generated `Cargo.toml`, `clippy.toml` and `lib.rs`, so `cargo clippy` shows most of them straight away. `flatcode verify` enforces them all. They cannot see everything, such as a retry loop on a lock or a default returned from a text match, so still read the code. Existing apps get the rules the next time you run `flatcode apply`.

**Invalid input.** A line that is not valid UTF-8 gets `ERR` like any other bad request, and the app carries on.

`apply` and `verify` first name any command, handwritten query or shared function with **no business rule yet**. They also list **scenario gaps**, the commands never shown accepted or never refused by their own rule. Refusals the dispatcher makes from the arguments alone don’t count. An empty list means each command has one example of each kind. It does not mean every condition is tested, so still refuse each condition separately and try each limit exactly and one past.

To change a plan, write only the new or replaced entries and merge them.

```sh
flatcode merge blueprint.toml change.toml > next.toml
```

Sections combine, other values replace the original. Comments stay and replaced entries are listed on stderr. Neither input file changes. To drop entries, put `remove = ["scenarios.old_name"]` at the top of the change. Review `next.toml` before applying it, then reassign each command whose rule or stored fields changed.

Choose routing on the first apply. Later applies preserve session and handler files, so review their signatures if arguments change. For persistence, the application owns replay and durable writes. Only append accepted commands. Check restarts separately.

For a final command that starts succeeding at a threshold, use `threshold_cases(commands, new_reference, maximum)` in the [console helper](../../tools/console_scenarios.py). Supply a function from value to command list and a factory for fresh reference state. Setup must always succeed. The helper finds the first successful value and checks expectations for its immediate neighbours within bounds. Replay the frozen cases against the app.

## Hand off a workflow result

When one generated workflow supplies the inputs to a business function, wire it before asking for code. The [Rust handoff helper](../../tools/workflow_handoff.py) reads structured JSON with `flatcode show handoff.intake --plan design.toml` and checks the record and workflow bindings against the applied index. For example, an architect with a parcel intake workflow and an exported `refunds` module can use the following.

```python
from tools.workflow_handoff import workflow_handoff

step = workflow_handoff(
    binary, app, "intake", plan=trusted_plan, entry="refunds", handler="pay_customers",
    output="Vec<(u64, u64)>", parameters={"cap": "u64"},
)
```

Use paths for `binary`, `app` and the architect’s frozen `trusted_plan`. Matching two index entries does not verify the checkout. In a disposable copy, put `step.starter` in the untouched `src/refunds.rs` export. The public function takes the raw records and calls intake. The private function receives its result and the cap. The architect supplies trusted Rust types and names. Use an owned return value because the adapter is local to the entry.

Give the coder `step.prompt(rule)`. Review the braced function body before calling `step.apply_approved(binary, app, "refunds", answer)`. Format the staged module. Start the test writer in a fresh session. When you have an independently approved calculation, ask it for [scenario inputs](../../tools/scenario_pass.py) only.

```python
from tools.scenario_pass import run_scenario_pass

run_scenario_pass(
    binary, app, "src/refunds.rs", rule, step,
    reference=refund_reference, generate=generate, approve=approve,
)
```

The reference takes immutable rows in the field order shown by `step.fields`, then the scalar arguments in order. Freeze it before generation. Keep it separate from the application and independent acceptance checks. The worker sees the rules and input shape. Flatcode checks the JSON, keeps the first of identical inputs, runs the reference twice and renders ordinary Rust tests with literal answers. Review the scenario names and whether each input reaches its intended rule. Agreement between repeated calls cannot establish that the reference is correct.

This path supports `u64` fields and extra arguments, with `u64`, `bool`, `Vec<u64>` or `Vec<(u64, u64)>` results. Return a Python list for a vector and tuples for pairs. For other shapes or rules without a trusted calculation, use `run_regression_pass(binary, app, "src/refunds.rs", rule, step.test_interface(), generate=generate, approve=approve)` and review each expected answer.

For [grouped rates](../../examples/blueprints/credits.toml), omit `reference` to derive expected results from the approved contract. Use the named export and entry, `parameters={"minimum": "u64"}` and `output="Vec<(u64, u64)>"`. The first record at the highest revision wins per key. Sum positive quantities per group, charge successive bands through each inclusive limit, ignore excess and add the optional bonus once at the active record threshold. Cap each award at `u64::MAX`, include amounts equal to the minimum and sort by descending amount then ascending group ID.

The Python calculation is independent of the Rust handler. The example supplies [a verified Rust helper](../../catalog/rust/data/numeric/fixed/add_band_charge.rs) for one band. Its proof covers the arithmetic alone. Keep independently authored acceptance checks for the business rules.

Both steps try the reviewed proposal on a disposable copy. The [Cargo helper](../../tools/cargo_repair.py) accepts only unambiguous machine-applicable edits inside the proposal. It can replace manual ceiling division in the handler and insert a compiler-suggested clone for a moved value in new tests. It reruns strict Clippy and tests after one repair attempt. Review a changed test proposal again. Resolve other diagnostics separately and run independent acceptance checks before adopting changes.

For later changes use the normal editor. For multiple workflows or custom input ownership, use the individual bindings instead.

## Navigate a generated project

From the generated root, try `flatcode context ready_to_print`. It puts the intended rule beside the current implementation, inputs, likely callers and related tests. If you only know the business terms, start with `flatcode find 'print eligibility'`. Stop when you have enough information.

| Question | Read-only command |
| --- | --- |
| Which paths and dependencies belong to each part? | `flatcode map` |
| Which file or declaration matches these words? | `flatcode find 'print eligibility'` |
| Where does this exact snippet appear? | `flatcode find data.latest_by_key@0.1.0` |
| What is the signature and who calls it directly? | `flatcode show ready_to_print` |
| What is the exact current source? | `flatcode read ready_to_print` |
| What does a workflow depend on? | `flatcode trace plan_production` |
| Who might be affected downstream? | `flatcode impact ready_to_print` |
| Which tests should I inspect? | `flatcode tests ready_to_print` |
| What was required and what evidence is available? | `flatcode evidence module.costing` |
| Which files differ from the scaffold? | `flatcode changes` |
| Which starters, missing files or parse errors need attention? | `flatcode issues` |
| Where does this diagnostic point? | `flatcode diagnose 'src/policies/ready_to_print.rs:4:1'` |

**Finding every recorded use.** Search by the full pin, `data.latest_by_key` or `pattern.latest_by_key`. The result separates definitions, generated calls, indirect selections and possible local, test or dependency calls. Ranges are inclusive. Use the start line with `read`. A changed or missing generated file can invalidate an exact location. Keyword matches on pattern files include their pins. Reapply the blueprint to record pins for older projects. Copied files and standalone exports have no recorded identity.

**Reading several files.** Copy the paths from `flatcode map` into one command, such as `flatcode read src/services/mod.rs src/domain/mod.rs`. The map includes generated paths, local files and module roots. A grouped read returns no source if any selection fails.

**Optional local specialists.** The [Python worker pool](../../tools/specialists.py) loads up to three specialists per process. Set `FLATCODE_MAX_SPECIALISTS=1` for minimum residency or `5` for more reuse. Share one encoder outside the pool. The cap counts loaded specialist bundles, excluding the encoder, coder and framework caches. It does not bound GPU bytes. Calls are serialized. A miss releases the least recently used bundle before loading its replacement. Close the pool when the worker exits.

For one assignment, register [architecture_loaders](../../tools/architecture_choice.py) with `SpecialistPool`. The local client supplies NumPy, trusted model weights and one encoding. Pass the centered option vectors, base logits and ordered labels as a tuple to `architecture_advice(pool, encoded)`. The default [0.96 cutoff](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#architecture-specialist-trial) uses the lower of two scores. Low scores skip specialist loading. A specialist can veto a proposal. Return `defer` to the architect for review, `clarify` for missing requirements and `none` for no fit. A pattern suggestion does not authorize generation. This pilot is separate from the Rust CLI.

**Assignment shortlists.** Before the first design, the harness can call `assignment_shortlists(dev_binary, briefs)` once for a map of assignment names to requirements. On a revision supply `plan=Path("blueprint.toml")` to omit generated patterns. The [local helper](../../tools/module_choice.py) needs sibling `flatcode` and `flatcode-dev` binaries from the same build. For example, after `cargo build --locked --bins` run this in the checkout.

```sh
echo '{"allocation":"Take the smallest available space","billing":"Sum capped payments per customer"}' |
  python3 -m tools.module_choice target/debug/flatcode-dev
```

Each assignment gets up to three advisory pins with purpose, interface and assumptions. The helper recognizes common wording for capacity selection and capped grouping. Other briefs use catalog search with conservative name matching. Empty lists are valid. The architect can reject every candidate. Only selected pins go in the blueprint.

**Cargo feedback.** In a trusted checkout run `python3 -m tools.cargo_feedback target/debug/flatcode test --root APP`. Use `clippy` for all targets with warnings denied. Both use the locked dependencies offline. The helper returns Cargo’s status and focuses on one failure, showing compiler advice and a likely related test or function when the index can locate them. Pass `--full` to also send the combined Cargo log to stderr. A syntax match is a lead. The helper never applies a fix or certifies the project.

**Worker replies.** The trusted harness can parse one trailing JSON lookup with `lookup_request`, for example `{"tool":"read","arg":"src/billing.rs"}`. A bare path must exactly match an entry in the caller’s `readable` list. Resolve reads and literal grep against the project’s permitted sources only. For a paired edit, `split_change` expects separate `=== body ===` and `=== tests ===` headings in that order. Use bare Rust or a single Rust fence around the answer or each section. Both helpers only parse proposals. The integrator still reviews the targets, applies each approved edit and checks the result.

**Editing one function.** In a trusted checkout, `flatcode edit ready_to_print` returns a version on the first line and the current function below it. Keep the version in the caller and ask the model for just the replacement body including braces. A whole function is also accepted if the signature and attributes match. Only its body is applied. Pipe the reply into `flatcode edit ready_to_print VERSION`. Use a unique name or a qualified name like `pricing::total`. Only application functions in `src` are eligible. The editor preserves the signature, attributes and surrounding source. It rejects managed files, indexed tests, invalid syntax and any intervening change to the file. On a stale version, inspect the new code before retrying. The lock coordinates Flatcode writers. Review the diff for concurrent external edits. Run Cargo separately on trusted code.

**Repairing one failed test.** If independent review identifies an incorrect application test, call `repair_failed_test` with the assigned path, rule and failed Cargo result. Only `propose` belongs to the worker. The integrator supplies `approve(view, body)` and `recheck()` for the full suite. A matching plain `#[test]` function is reduced to its body for review. The helper attempts one versioned edit and returns the actual recheck result. Multiple failures, a mismatch with the assigned module or a refusal stop the repair.

**Editing application tests.** Add plain `#[test]` functions to an existing application-owned `src/**/tests.rs` or a single top-level `#[cfg(test)] mod tests { ... }` in an application source file. Inline modules only allow additions. A change anywhere in the file invalidates the edit. The [trusted harness](../../tools/tool_guard.py) keeps versions out of prompts.

| Inspect | Send on stdin after review |
| --- | --- |
| `flatcode edit-tests FILE` lists imports, helper signatures and test names | New tests only to `flatcode edit-tests FILE --apply VERSION` |
| `flatcode edit-tests FILE NAME` opens one case | Braced body only to `flatcode edit-tests FILE NAME --apply VERSION` |
| `flatcode edit charge --tests FILE` includes referenced local constants and the test outline | First line holds the function version followed by the append version. Apply each as above. |

Writes are separate. Stage paired edits in a disposable checkout and review both before adopting them. Refresh after a stale edit. Managed files and external checks are excluded. Syntax and naming checks cannot establish that an assertion is correct. Run the original and added tests and the independent acceptance suite.

**Separate test pass.** After integration, call [`run_regression_pass`](../../tools/regression_pass.py) in a disposable copy of a trusted Rust 2024 project. Supply the binary, root, test path, approved rules and callable interface. The caller provides two callbacks.

- `generate(prompt)` starts a fresh session without workspace access or prior conversation. Keep implementation, test bodies, diagnostics and independent checks private.
- `approve(view, proposal)` independently reviews the formatted code, including each expected result and any side effects. Only an explicit `True` allows the write. Reject a bad batch and resubmit reviewed cases separately.

The helper runs formatting checks, strict Clippy and unfiltered offline tests. It checks that Cargo reported each new case passing under its conventional Rust module path. A failed preliminary check stops the write. A failed final check leaves the additions in the disposable project for diagnosis. Run independent acceptance checks separately before adopting the changes.

**Selecting additions.** With trusted fault edits and independent Cargo targets, use [`select_regressions`](../../tools/regression_selection.py) on the original application before adopting the reviewed batch. Supply the binary, root, test path, approved Rust, named `faults` mapping each label to a unique old and replacement text pair, baseline target `counts` and the set of `independent` targets. For separate tests, set `production` to the application source to mutate. Use `required` for module-qualified proposed tests that must stay.

The selector works on copies. It keeps required cases, then repeatedly picks the case detecting the most remaining missed faults, breaking ties by name. It replays the selection and returns proposed `source`, the tests to `keep`, any `missed` faults and the three sets of measurements. Review before applying to a fresh copy. With no approved faults, review the full batch normally.

**Choosing a name.** Use a qualified binding like `policy.ready_to_print`, an indexed project path or a returned `path:line` to disambiguate. Search ranks names ahead of matching words in declarations, comments, paths and contracts. It recognizes a small vocabulary of related terms and shows up to 16 hits. If no declaration matches, it looks for all the words in the same source file. For a symptom with four or more distinct keywords like `flatcode find "cancelled orders are still being shipped"`, it can fall back to declarations that contain at least two distinct terms. Treat partial matches as leads. Use `grep` for arbitrary text. A file path reads the full Rust file, including unparseable code. A symbol selects the declaration. Grouped reads label each location in request order. Context excerpts flag truncation.

**Speeding up repeated queries.** To reuse parsed declarations, set `FLATCODE_CACHE_DIR` to an existing private directory outside the checkout. Use an absolute path. Flatcode creates one [disposable SQLite database per checkout](provenance.md#query-index-and-api). With the variable unset it reads the project without a cache.

**Applied design and current files.** Generation saves names, relationships, handoff details and starter fingerprints in `.flatcode.json`. Use `--plan FILE` with `task` or `show` for a draft. Generate into a fresh directory for an incompatible manifest. Each query inspects current files without executing project code. `changes` compares managed files and initial starters, lists additional local sources and identifies planned callers. It has no Git history. `diagnose` takes an existing message containing a project-relative location. It displays nearby lines and possible tests, even if a build cannot start.

**Limits.** Trace follows the applied design and source references separately, up to six levels and 48 links each. Impact follows references in reverse. `+1` means a direct link. Aliases, methods, conditional compilation and macros can hide or add matches. Confirm important references in source or with compiler tooling. A test declaration or proof file gives a location to inspect. The index cannot establish that the working tree passed. Use the trusted plan and independent checks for verification.

## Portable command-line checks

For a Rust binary that reads lines from standard input, an architect can supply independent examples without requiring a particular implementation. From the Flatcode checkout, with Python 3.11+ and rustfmt, run the following against a trusted app with a matching binary name.

```sh
mkdir -p app/tests
python3 tools/behavior_checks.py checks.toml app/tests/behavior.rs
cargo test --manifest-path app/Cargo.toml --test behavior
```

```toml
binary = "rates"

[latest.rate]
suffix = "SHOW 5\n"
older = { row = "RATE 5 1 10", output = "10\n" }
newer = { row = "RATE 5 2 20", output = "20\n" }
tie = { row = "RATE 5 2 30", output = "30\n" }
```

Set `binary` to the Cargo target. Each `row` is one line without its newline. Give each row the output it would produce alone. Supply exact stdout including final newlines. An optional `prefix` supplies complete input lines before each case.

- `latest.<name>` checks each record alone and both arrival orders for an older and newer record, a tie with the newer record (first wins), and an optional later withdrawal. Use `suffix` for input after the records.
- `capped_sum.<name>` takes a known subtotal and three rows with amounts that bring it below, exactly to and above the cap. Use decimal strings for large unsigned values. The generator adds before clamping to `cap` (default `u64::MAX`), substitutes `{total}` once per expected output and prepends optional `output_prefix`.

Review the examples against the business rules. The generator cannot infer prices or revision numbers from arbitrary rows. It creates a new file and refuses to overwrite existing tests. Cargo checks successful exit and exact stdout. These sampled tests do not certify the app or replace independent acceptance checks.

## Application contracts

The [print shop plan](../../examples/blueprints/pressroom.toml) assigns wiring to `contracts.main` and pricing to `contracts.costing`. Each section names a `responsibility` and at least one `checks.<name>` with a `kind` and an `ensures` statement. A module name identifies its starter file in `src/`. Reapplying preserves business code. Wire newly added modules into an existing main yourself.

1. The architect keeps an approved plan with a sibling `checks/` directory outside the implementation workspace. Give the integrator a working copy of the plan. For a single calculation, supply the relevant assignment and public examples. Keep the original and validators under independent control.
2. The agent runs `flatcode apply blueprint.toml --out .`, implements the modules and writes local tests. The generated guide summarizes the plan. Scaffold checks leave application acceptance pending.
3. The reviewer runs `flatcode verify approved/blueprint.toml --out app` with the approved plan. Each check calls a same-named Rust function in `checks/<module>.rs`. The reviewer owns these functions. They run as child modules of the binary and can call the real entry point with `super::board`.

| Kind | Architect supplies | Evidence |
| --- | --- | --- |
| `example` | `given`, `expected` and a function that returns the actual result for the input | Flatcode compares the two values. Use booleans, nonnegative TOML integers, strings or homogeneous lists, including nested lists. Rust receives `bool`, `u64`, `String` or `Vec`. |
| `unit`, `property`, `overflow` | An argument-free function returning `()` with independently written assertions | Only the exercised cases, bounds and inputs. See [rounding and saturation](../../examples/blueprints/checks/costing.rs). |

Verification rebuilds the scaffold, compares managed files, stages the project's Rust sources from `src/` and `tests/`, and checks formatting, strict Clippy, inherited tests, application tests, named checks and doctests. It always runs fresh. Unknown kinds, missing functions, ignored checks or failing tests block success. Changing an expected value requires updating the architect's plan and reapplying it. This checks observed behavior and leaves code placement to review.

Use trusted code or an isolated runner with a read-only approved plan. Verification executes Rust in a temporary build, which provides no OS sandbox. This path targets one generated binary with the generated manifest and pinned toolchain. Extra binaries, build scripts and project Cargo overrides are unsupported. A successful run records no reusable business certification or formal proof.

## Scheduled totals

A contract can connect two existing workflow outputs. The [print shop](../../examples/blueprints/pressroom.toml) declares the following bindings.

```toml
[contracts.costing.scheduled_total]
schedule = "plan_production.press_runs"
consensus = "review_quotes.current_quotes"
quantity = "copies"
rate = "cents_per_pack"
accepted = "accepted"
rule = "price_job"
```

The schedule must use a selection also returned by its workflow. Both numeric fields are unsigned 64-bit values. The consensus must require agreement on the rate and acceptance flag. The architect chooses matching ID spaces and units. Only use this operation where summing with saturation at `u64::MAX` is appropriate.

The integrator calls `production.costing(&review, costing::price_job)` on the existing results and handles errors. No feed is read again. Only IDs in the scheduled waves reach the join. A missing, declined or disputed offer adds the scheduled ID to the sorted `missing` set. Zero is a valid accepted rate. The original review retains every dispute. A planner error or a scheduled ID absent from the selection returns an error.

The worker implements only `pub fn price_job(copies: u64, cents_per_pack: u64) -> u64` and its tests. The [working caller](../../tests/fixtures/print_shop/main.rs) exercises the binding. Generation tests the connection with a sample calculation. Verification checks the declared signature and runs the architect’s independent application checks. Passing examples cannot establish whether an arbitrary application always uses the supplied method.

## At a glance

```mermaid
flowchart TB
    Intent["Intent and decisions"] --> Intended["Intended architecture"]
    Source["Source, tests and dependencies"] --> Observed["Observed architecture"]
    Intended --> Reconcile["Reconciliation"]
    Observed --> Reconcile
    Reconcile -->|Aligned| Current["Current architecture and queries"]
    Reconcile -->|Drift or violation| Decision["Adopt, restore or supersede"]
    Decision -->|Approved transaction| Intended
    Decision -->|Approved transaction| Source
```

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

Every meaningful source-level entity has a stable identity and exactly one architectural owner. This covers modules, functions, structs, enums, traits, trait implementations, constants, static items and important state objects. Local variables, expressions and temporary values are ephemeral and stay inside their containing entity. Entities that exist only inside a generated snippet instance may keep instance-scoped identities until they carry a project contract, requirement or ownership decision; promoting one to a project entity is an explicit change.

The owner is the lowest architecture node responsible for the entity. An entity may participate in relationships with many other nodes; it still has one owner.

| Identity | Purpose | Stability |
| --- | --- | --- |
| Stable entity ID | Permanent reference used by contracts, evidence, requirements and transactions | Survives renames, file moves and implementation replacement |
| Architectural address | Human-readable location such as `job_runner.scheduler.is_due` | May change when the design changes |
| Language symbol path | Language-level name such as `crate::scheduler::is_due` | Changes on rename or module move |
| Source location | File and span in the current checkout | Ephemeral; never a durable reference |
| Snippet instance ID | Provenance for a managed implementation | Changes when a new instance is created, including upgrade, replacement, reconfiguration or slot fill |

Stable IDs are opaque. They are never derived from a name, path or line number. A function that moves to another file is still the same entity; replacing its implementation through a new snippet version updates provenance while preserving the entity ID when the architectural role is unchanged. An ID is preserved only while the role and owner are unchanged and the interface change is compatible or approved. Splitting one entity, merging entities or changing the role is an identity decision: the engine records which IDs continue, retires the rest and never reuses them. The basis for a recovered or moved identity is recorded with the decision.

For semantic operations, the engine carries identity through the change. For out-of-band edits, it reindexes the source and attempts deterministic re-identification. Source markers and committed source-binding hints help carry identity and are advisory anchors, not authority: a marker never creates or overrides a committed ID. Missing, duplicate or conflicting markers are drift. When names, paths, signatures and committed hints cannot identify an entity unambiguously, the result is drift for a human or architect to reconcile, not a silently reassigned ID. Storage and marker rules are in [provenance and storage](provenance.md#source-markers).

This illustrative query uses a short alias for the entity ID. Persist the full [opaque identifier](provenance.md#m1-decisions).

```yaml
entity:
  id: fn_01925
  name: is_due
  owner: job_runner.scheduler
  source: src/scheduler.rs
  contracts: [never_dispatch_early]
  relationships:
    called_by: [dispatch_due_jobs]
```

This is a view, not a committed record. The source location and relationships are observed facts, and inherited contracts remain owned by the pinned snippet.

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

Documentation overlays that supply project-specific purpose, parameter meanings and units use the same entity IDs. They are architecture state, not local source comments, so they survive an implementation replacement. Observed doc comments are attached to symbols in the symbol model. See [Documentation and comments](documentation.md).

## Architecture shapes

A shape is a versioned [architecture snippet](snippets.md#recursive-composition). Bind parameters and fill typed slots to specialize its graph. Use the same package, review, lock, lifecycle tests and evidence rules as any other snippet.

| Element | What the architect supplies |
| --- | --- |
| Role | System, component, interface, operation, state or data type. Every role except the root has one owner |
| Port | A provided or required operation, message source or sink, or state reader or writer, with type, direction, multiplicity, execution contract and limits |
| Edge | A relationship above, a directed `connects` between compatible ports or a `supervises` edge for lifecycle control |
| Slot | A typed architecture, implementation or verification gap with an owner and blocking obligations |
| Rule | A constraint, lifecycle transition or guarantee with its enforcement method |

Ownership forms one tree. Supervision must be acyclic. Pipelines, actor groups, state machines, request/reply and fan-out are combinations of these elements. Declare feedback paths, capacity, delivery, failure and shutdown behavior where they apply. Reject undeclared cycles and incompatible port direction, type or multiplicity. Adapters map the graph to language constructs.

The engine filters candidates. A specialist can explain trade-offs. The architect selects a shape or defines a project subgraph. A child must accept every permitted input, preserve or strengthen guarantees, and fit the required ports, ownership, execution, dependencies and budgets. Keep missing structure as an architecture slot and missing evidence as a verification slot. Partial graphs carry both forward.

Changing a child or binding creates a new instance. Update affected parent pins, then recheck interactions and dependent claims.

## The job runner

The first application runs in one process. Use one worker to expose ordering and shutdown problems without introducing a pool. Keep the scheduling decision synchronous and side-effect free. Pass in the time so tests can control it. Sending and receiving work are asynchronous.

| Owner | Responsibility | Failure to test |
| --- | --- | --- |
| `JobStore` | Own job state and validate every `JobLifecycle` transition. | A duplicate start or a late result cannot overwrite a terminal state. |
| `JobScheduler` | Read scheduled jobs and evaluate `is_due(scheduled_at, now)`. | Before the scheduled instant, no job starts. At and after it, an eligible job can run. |
| `JobCommandQueue` | Carry `RunJob` in accepted order. | A full queue leaves the job pending. A closed queue reports a typed failure. |
| Worker | Request permission to start, execute and report an outcome. | Cancel a queued job. The store refuses the start even if its message is already in the queue. |
| `WorkerSupervisor` | Observe worker exits and coordinate shutdown. | Stop intake with the queue full. Account for outstanding jobs and join the worker. |

The store allows at most one outstanding dispatch per job. Only the store can authorize a start, and only for a dispatch from the scheduler. A cancelled job cannot be restarted by an old message. Keep worker failure visible to the caller. This pilot makes no delivery guarantee across process crashes.

## egui and backend architectures

Expose one backend through two entry points. A headless service handles typed requests and replies. An egui desktop application submits commands and renders snapshots. Use the same scheduler, store and worker in both. The backend owns job state and eligibility. The UI owns selection, form input and display state.

Use one compact [window action row](../../catalog/rust/ui/egui/chrome/window_chrome.rs). Keep the app name in OS metadata and leave the header free of branding. Put window actions such as Add and Save beside the native controls. Keep field actions beside their inputs. Reserve space for dragging and preserve keyboard focus. On macOS, share the native title bar. Elsewhere keep system decorations.

Use [Zed](https://zed.dev/docs/visual-customization) and [Codex](https://openai.com/index/introducing-the-codex-app/) as references for spacing and hierarchy. Follow [Fastframe](https://fastframe.dev/) for tools and widgets. Give the primary action emphasis, use quiet secondary controls and label icon buttons for keyboards and screen readers. Review empty, busy, full, disabled and failure states at compact and default sizes.

Keep rendering independent of worker progress. Submit commands without waiting on the UI thread. If the bounded queue is full, show that submission is pending or rejected. Keep cancellation and shutdown available even when the job queue is full. Match acknowledgments and outcomes by job ID. Ignore older snapshots once a newer revision has been displayed.

Pause the worker, fill the queue and cancel a queued job from the UI. After the backend confirms cancellation, release the worker and deliver an older snapshot. Check that the job never runs and the UI still shows it as cancelled. Close the app with work outstanding and verify that the supervisor accounts for it. Use a measured workload for any [frame or latency budget](performance.md#performance-requirements-and-policies).

## Architecture is an enforced contract

Check port types, direction, multiplicity, capacity and ownership before assembly. Reject an unbounded sender at the bounded port. Reject a worker that writes directly to the store's state. An intentional boundary change needs an approved architecture transaction.

A compatible graph still needs a test that observes **when work starts**. Use a controlled clock and drive the real path from scheduling through dispatch to the worker. Check cancellation, saturation, failure and shutdown on the composed system. Use [measurements](performance.md) for timing budgets and checked analysis for complexity bounds.

## Intended, observed and reconciliation

The following describes the planned compiler-backed comparison. Source changes arrive from human IDEs, conventional coding agents, snippets, code generation and Git merges. After any source or dependency change, the engine reindexes and compares observed architecture with intent.

Drift is reported with its expected owner and required action. Examples:

| Drift | Example | Required response |
| --- | --- | --- |
| New entity | A function added in an IDE | Assign an owner and prove it belongs to the intended design |
| Removed entity | A required function deleted | Restore it or obtain an approved architecture change |
| Changed interface | A public signature changed | Update contracts and revalidate evidence |
| New dependency or ownership violation | Worker mutates job state directly | Reject, or approve an architecture change |
| Generated region changed | A generated snippet body was edited directly | Report `source_modified`; affected inherited evidence is not current; repair, replace or detach |
| Protected artifact changed | A validator, contract, acceptance criterion, required documentation or pinned benchmark was edited | Report `protected_artifact_modified`; block certification until approved and revalidated |
| Marker conflict | A marker is duplicated or names an unknown entity | Resolve the identity; never reassign silently |
| Stale evidence | A contract or dependency changed | Revalidate the affected obligations |

Reconciliation never silently rewrites the intended architecture to match the source. It produces a diff, labels violations, invalidates affected evidence and offers transactions: adopt the observed change, restore the intended design, or supersede the design. Those transactions follow [semantic editing](semantic-editing.md) and are subject to validation.

A conventional agent that edits source directly is allowed to do so, but it becomes an external change: the engine may adopt it, reject it or require reconciliation. Direct editing is not a way around architecture rules.

## The human view

Flatcode’s own GUI is deferred. Humans and agents must be able to query the same graph at different levels of detail.

| Zoom level | What the reader sees |
| --- | --- |
| System | Major systems and responsibilities |
| Subsystem | Component boundaries and dependencies |
| Component | Interfaces, owned state and requirements |
| Object | Types, ownership and relationships |
| Function | Implementation, contracts and provenance |
| Verification | Evidence, assumptions and outstanding obligations |

Useful views include the architecture hierarchy, dependency and call graphs, data flow, implementation progress, architectural diffs and verification coverage. These are queries over the model, not separate documents that must be kept in sync.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Lost marker | Record drift. Recover only in a transaction with one unopposed match on owner, parent, kind, normalized interface and a surviving binding or structural digest. Escalate all other cases. |
| Q2 · Enforcement | Tag each constraint with a graph predicate, behavioral check, proof or measurement. Incomplete extraction means unknown. A graph pass covers only the predicate. |
| Q3 · History | Preserve retired IDs, role and owner history, predecessor links, decisions, pins, claims and receipts. Keep source and graph revisions in Git. |
| Q4 · Branch conflicts | Deduplicate identical records. Freeze competing identities and dependent claims until an approved lineage decision and revalidation. Unrelated work can continue. |

## Related documents

- [Snippets](snippets.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Documentation and comments](documentation.md)
- [Semantic editing](semantic-editing.md)
- [Verification](verification.md)

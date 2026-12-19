![Flatcode banner: architecture-first, verification-driven software synthesis](.github/assets/flatcode-banner.svg)

# Flatcode

> Architecture-first, verification-driven software synthesis for small language models.

[![On-demand CI on main](https://github.com/SharurTrading/flatcode-rs/actions/workflows/ci.yml/badge.svg?branch=main&event=workflow_dispatch)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/ci.yml) [![PR Gate workflow status](https://github.com/SharurTrading/flatcode-rs/actions/workflows/pr-gate.yml/badge.svg?event=pull_request_target)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/pr-gate.yml) [![Issue Gate workflow status](https://github.com/SharurTrading/flatcode-rs/actions/workflows/issue-gate.yml/badge.svg?event=issues)](https://github.com/SharurTrading/flatcode-rs/actions/workflows/issue-gate.yml)

Flatcode aims to help small coding models write correct Rust that people can read, test and change. The agent asks for a capability and chooses where the Rust goes. [Flatcode can deliver one ordinary source file](#ask-for-a-snippet) with its helpers and tests. The application has no Flatcode dependency. The agent names things in the language of the business, writes the application rules and edits the project as requirements change.

The name comes from flatpack furniture. The parts come with instructions for putting them together. In Flatcode, each part also comes with checks that tell you whether it fits and what it guarantees.

**[Registry proof of concept](docs/proof-of-concept.md)** — All six final solutions passed 11 independent checks. Each application test suite caught all six injected faults. With a separate layout agent, Terra earned a stronger code review and Luna needed two repairs. The trial found no difference in final correctness on these cases.

## What we are trying to achieve

| Goal | What changes |
| --- | --- |
| Higher-quality code from smaller models | Reviewed components supply the algorithms and failure handling. Agents express business rules in the project’s vocabulary, with focused tests. |
| Less duplicated validation | Registry checks, benchmarks and proofs cover specific guarantees. Projects can reuse applicable evidence and test their own integration and business rules. |
| Comparable cost over time | Agents can spend fewer output tokens on implementation. Count the full cost of finding, integrating, repairing and maintaining the code. |

The aim is for someone new to the project to read the code in the customer's vocabulary, find the rule they need to change and know which tests protect it. The architecture, decisions and evidence travel with the code so the next developer or model can pick up where the last one stopped.

**[Try the desktop demo](#development)** with `cargo run --locked --example job_desktop -- --demo`. Search the local catalog, assemble checked modules and write your business rules in Rust. The examples use development fixtures. No registry packages have been published.

## The idea

A state machine is still a state machine when it governs a job lifecycle. A bounded queue is still a bounded queue when it carries jobs to workers. What changes between businesses is who owns the state, which transitions are allowed, what the messages mean and what happens when something goes wrong.

Flatcode packages those reusable mechanisms as **snippets**. Flatcode supplies the architecture, code and checks. The caller names the parts, supplies inputs and decides what each result means. A **slot** marks a precise piece of work that remains.

Suppose a customer says, “No job may start before its scheduled time.” The model needs to understand when a job becomes eligible. It can leave queue management, worker supervision and shutdown to components that already carry those checks.

| Objective | Question | Evidence |
| --- | --- | --- |
| Correctness | Can a job start early? | Control the clock. Check that the worker waits before the due time and can start at or after it. |
| Architecture | Can a worker bypass the scheduler? | Check ownership and allowed paths, then try to start a job without authorization. |
| Performance | Can the runner meet a dispatch latency budget under load? | Measure the complete path on the required hardware and workload. |

### How a change moves through Flatcode

In the planned workflow the architect makes the design choices. The engine controls assembly and validation. The implementation model sees one bounded task. Its output can focus on the rule because the queue, supervisor and their tests already exist.

```mermaid
sequenceDiagram
    participant H as Human and architect
    participant E as Flatcode engine
    participant R as Snippet registry
    participant M as Implementation model
    H->>E: Set requirements
    E->>R: Find compatible parts
    R-->>E: Return parts and checks
    E-->>H: Preview bindings and gaps
    H->>E: Confirm the design
    E->>E: Check the skeleton
    E->>M: Send the eligibility slot and contract
    M-->>E: Return a candidate implementation
    E->>E: Validate and measure
    E-->>H: Show results or blockers
```

## What a snippet carries

A [snippet](docs/design/snippets.md) is a versioned package. It can supply a function, a component or an entire application architecture.

| Part | What travels with it |
| --- | --- |
| Implementation and bindings | Idiomatic code, configurable names, types and parameters |
| Contract and documentation | Assumptions, guarantees, error cases and executable examples |
| Architecture | Ownership, interfaces, dependencies and typed slots where needed |
| Validation | Required tests, property checks and proofs for the declared guarantees |
| Performance | Applicable resource bounds, benchmark workloads and measurement settings |
| Provenance | Exact version, dependency pins and the evidence for this instance |

The implementation, docs, checks and benchmarks share one set of bindings. A new algorithm gets a new version. Each project can [trust matching registry evidence or rerun protected checks](docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse). It still tests its own bindings, interactions and business requirements. When a binding changes, the engine identifies which results need fresh evidence.

### Finding the right parts

An agent should be able to ask, “How do I import files in the background without freezing my egui app?” The [catalog](docs/design/snippets.md#discovery-and-compatibility) can return a suitable architecture, the components it needs and the business rules still to write. A future [small local model](docs/design/specialist.md#structured-brief) can translate the request into searches and explain the trade-offs.

Rust implementations and tests live in ordinary `.rs` files. Each package has [one home](registry/rust/README.md#where-a-package-lives), even when people find it under several names.

## Snippets compose recursively

An [architecture shape](docs/design/architecture-model.md#architecture-shapes) describes how smaller parts fit together. Each of those parts can be built from other snippets. A slot specifies exactly what would fill the gap.

- An **architecture slot** accepts a component whose interfaces, ownership and behavior fit the design. A queue with no capacity limit cannot fill a bounded queue slot.
- An **implementation slot** accepts business logic, such as the rule for when a job is due.
- A **verification slot** identifies missing evidence, such as a test that a cancelled job stays cancelled.

### A high-level example

In the job runner, the scheduler needs a decision about eligibility. The worker needs a supervisor. The business rule can change independently of how the worker shuts down.

```text
Job runner
├── JobStore
│   └── JobLifecycle
├── JobScheduler
│   └── is_due(scheduled_at, now)   ← business rule
├── JobCommandQueue
│   └── RunJob                     ← bounded delivery
└── WorkerSupervisor
    └── Worker
        ├── Cancellation
        └── Shutdown
```

Each child keeps its own checks. The parent tests their interaction. A queue can deliver every message in order and still deliver a job that was cancelled while waiting. The [assembled runner](docs/design/architecture-model.md#the-job-runner) must show that the worker refuses to start it.

## Business logic is the work

Use the scaffold to get started. Give the finished code names a person in the business would recognize. The [architect brief](docs/design/development-lifecycle.md#how-to-brief-the-architect) asks for a preview of the public interface, documentation and tests before generating code.

### First pattern set

| Reusable mechanism | Name in the job runner | What to check |
| --- | --- | --- |
| State machine | `JobLifecycle` | Reject an illegal transition without changing state. |
| Single state owner | `JobStore` | Prevent duplicate starts and stale updates. |
| Bounded channel | `JobCommandQueue` | Exercise ordering, capacity, cancellation and close. |
| Service supervisor | `WorkerSupervisor` | Report a failure and stop cleanly with a full queue. |

## A simplified Rust snippet

The registry knows about division. The job list knows about pages. A **binding** maps the reusable operation to the project’s own names and types.

| Binding | In the registry | In the project |
| --- | --- | --- |
| Operation | `floor_div(dividend, divisor)` | `full_pages_for_items(item_count, page_size)` |
| Precondition | `divisor > 0` | `page_size > 0` |
| Guarantee | Largest whole quotient | Number of completely filled pages |

This illustration uses Verus annotations. The [working demo](#development) uses `NonZeroU64`, Rust tests and a separate mathematical check in Z3.

```rust
use vstd::prelude::*;

verus! {

pub fn full_pages_for_items(item_count: u64, page_size: u64) -> (pages: u64)
    requires
        page_size > 0,
    ensures
        pages as int * page_size as int <= item_count as int,
        (pages as int + 1) * page_size as int > item_count as int,
{
    item_count / page_size
}

} // verus!
```

The first inequality says the pages fit. The second says one more full page would need more items. A function that always returns zero would pass the first check alone.

Thirteen jobs at six per page fill **two** pages. Displaying every job takes **three**. Even a successful proof of floor division would answer the wrong question for that second request. The architect must choose the right contract, and the caller must reject a zero page size.

We chose this small proof obligation to test whether the contract survives a rename and a change of context. For other snippets, [choose validation by risk](docs/design/snippets.md#how-much-validation-is-enough). A pure helper may need only examples, boundaries and error cases. Skip timing without a performance question. A service with a throughput commitment needs a benchmark of the service.

## Rust MVP goal

Plan for **roughly 2,000 validated Rust snippets** across shared Rust building blocks, egui interfaces, backend services and the architectures that connect them. The test is whether a small local model can assemble and change a real application while the business logic stays easy to find.

1. **Try the idea early.** Bind the page calculation and build the headless job runner. [Compare two local models](docs/design/evaluation.md#first-measurable-slice) with and without the scaffold before growing the library.
2. **Reuse the backend.** Run the scheduler as a service. Give it an egui desktop client that lists jobs, shows progress and cancels work. Keep the scheduling rule in one place.
3. **Test the whole application.** Slow down the worker, fill the queue and cancel a job from the UI. Can the user still interact with the application, see the correct outcome and close it cleanly?

Follow the [build plan](docs/scope.md#rust-mvp) and [track progress on #4](https://github.com/SharurTrading/flatcode-rs/issues/4). Report [application cases](docs/scope.md#application-acceptance-cases) alongside the count. A queue reused by ten applications counts once. Measure the validation work those applications can safely reuse. Compare against a larger model before claiming frontier quality.

## Development

With rustup installed, try the native job queue. The demo pauses one real worker, fills its bounded queue and leaves a job pending. Cancel a queued job, resume the worker and dispatch the pending job. Omit `--demo` to start empty.

```sh
cargo run --locked --example job_desktop -- --demo
cargo run --locked --example job_runner -- --service 1
```

The second command starts the headless service. Type `help` for commands and `shutdown` to finish. Both clients use the same in-memory runner. Each process owns its own session.

### Explore the catalog

Run `cargo run --locked --example workbench` to browse the catalog in a desktop built from its own egui components. Start with a worker service, a background pipeline, a local record store or the desktop workbench. Inspect the assumptions and copy the assembly command.

```sh
cargo run --locked -- catalog --modules --architectures
cargo run --locked -- find --completion async "cancel superseded background work"
cargo run --locked -- assemble runtime.worker_service ../service --with storage.local_store
```

The first command lists reusable architectures. `--completion` describes how a call returns its result. A synchronous operation can still block. Keep file I/O off the UI thread. The [offline service test](tests/scenarios/offline.rs) connects workers to the store and checks shutdown and recovery.

### Ask for a snippet

The architect chooses the module layout. Ask for a capability and give the new file a name that fits the application.

```sh
flatcode get "dependency cycle detection" --out src/scheduling/cycles.rs
```

Flatcode runs the assembled module’s tests locally before writing the file. The file includes the graph helpers and their tests. Declare `mod cycles;` in your scheduling module and call `cycles::cycle_members(&inputs)`. Your code decides what to do about a cycle.

Omit `--out` to print only Rust to stdout. The public API, assumptions and required Cargo dependencies go to stderr. Flatcode creates missing parent directories and refuses to overwrite a file. It leaves your manifest and module declarations alone.

Use `flatcode get - --out src/production.rs < brief.md` to pipe one capability. A close match may require an explicit ID. Preview with `flatcode --find - < brief.md`.

### Delegate a stage

Give the [Flatcode agent](docs/design/development-lifecycle.md#one-stage-three-roles) a short capability request. Keep the business rules and acceptance cases with the architect. A coordinator can use the [in-process session](src/interfaces/stage.rs) or start one process per stage.

```sh
flatcode stage planned "strongly connected components"
```

1. Send the first stdout line to the layout agent. Ask for a choice from each list and a new path under `src/`. The agent needs no tools or workspace access.
2. Write its JSON reply to stdin and close stdin. For example, when choice 1 fits, send `{"files":[{"choice":1,"path":"src/graph/groups.rs"}]}`. A reply like `{"clarify":"Do you need groups or build order?"}` ends the exchange without writing files.
3. Save the second line of a successful delivery as `delivery.json` outside the editable project. Give the business agent the `business` field, files and requirements. Declare the returned roots in the crate, for example `mod graph;`, and import `graph::groups::strong_components as dependency_groups`.
4. Run `flatcode stage --check planned < delivery.json` from the coordinator, then run the project's CI. The check compares supplied files against the trusted original. It cannot authenticate a replaced record or validate business behavior.

For multiple needs, use `--and` between requests and return one file per request in order. Each can have its own filters. Use lowercase Rust module names. Flatcode creates nested `mod.rs` files and installs the new directory only after every export passes its local checks. The parent directory must already exist. The client supplies the agents, their permissions and the destination.

### Connect application rules

For example, `flatcode get "incremental scheduling" --out src/production.rs` accepts the caller’s records.

```rust
let rows = orders.iter().map(|order| (order.id, &order.inputs, order.days));
let delivery = production::schedule_records(rows, revised_ids)?;
```

The caller decides which orders changed. The module checks the graph, follows dependencies and calculates timings for affected orders. Cached inputs finish at zero. When your application sets its own timing rules, call `production::plan_records` with pairs of IDs and inputs to get just the waves.

Use `flatcode get --reuse` to reuse passing export checks on a trusted local account. Matching requires the same formatted code, dependencies, checks, tools and environment. A miss runs the checks. Omit `--reuse` for a fresh run. This covers the exported module’s tests. Proofs and application checks remain separate.

Give the coding agent this instruction.

> Start with the supplied API and assumptions. Use `flatcode get` for missing components. Choose names that fit the business. Read source when details are missing. Wire the module into the app, test your decisions and run tests and Clippy after integration or edits. Search silently and summarize once.

For a component with a formal specification, `flatcode get --verus data.page_range --out checks/pages.verus` exports the verification source. Use `flatcode prove data.page_range` to check the catalog version. An edited copy needs fresh evidence.

### Optional shared library

`flatcode add "I need a fast search"` checks the record index and links a local Rust library through Cargo. Choose this workflow for shared helpers and replayable checks across several components.

For several operations, ask once. Flatcode resolves every request before changing the package, then checks the combined library with shared dependencies included once.

```sh
flatcode add "faceted records" --and "change impact schedule"
```

A catalog tool can use [FacetedRecordIndex](catalog/rust/search/records/indexing/faceted_record_index.rs) to search by text and tags, and [change_schedule](catalog/rust/data/graphs/planning/change_schedule.rs) to schedule changed items and their dependents. The application decides which items changed and which previous results are still valid.

`flatcode add` keeps checked code and evidence under `flatcode_parts/` at the workspace root. It updates the requesting package's dependencies and the workspace exclusion when needed. It leaves application source alone. Commit the library with the Cargo changes. Repeating a request checks the existing selection. An ambiguous request leaves the package untouched and suggests a match. A tie or a related broader or narrower operation can add a second choice. Retry with a suitable ID. Flatcode also stops if the installed library was edited.

### Inspect or assemble separately

Use `flatcode --find "fast search"` for a read-only preview. An architect can also supply the project brief on standard input.

```sh
flatcode --find - < brief.md
```

For several operations, repeat `--find` in one call. Include the workload when it affects the choice. For one path use [weighted route](catalog/rust/data/graphs/routing/weighted_route.rs). For costs from one source to many destinations, call [weighted distances](catalog/rust/data/graphs/routing/weighted_distances.rs) once.

```sh
flatcode --find "current records" --find "ranked page"
flatcode assemble data.current_ranked_page
```

Each numbered match gives a pinned interface and its assumptions. Flatcode looks for one module that combines the first choices. If it finds a unique combination for a subset, it lists the request numbers that belong together. Check the public interface and units before using it.

Here the [combined function](catalog/rust/data/records/revisions/current_ranked_page.rs) keeps the first update on a revision tie and accepts a zero-based page number. For a later update winning a tie and an arbitrary starting position, try `flatcode --find "latest revisions last wins rank offset limit"`. The [offset variant](catalog/rust/data/records/resolution/latest_ranked_slice.rs) accepts zero limits and checks overflow before filtering. Use smaller pieces or plain Rust when neither fits.

Use `flatcode guide` for the folder map. For a shortlist, `flatcode search "I need a fast search"` returns up to three choices. “Fast” is a hint. Measure performance with your data. The [record index](catalog/rust/search/records/indexing/record_index.rs) ranks keyword matches. The [egui browser](catalog/rust/ui/egui/results/record_browser.rs) adds paging and an inspector.

For example, a print studio might need a [serial worker](catalog/rust/backend/scheduling/dispatch/serial_worker.rs), [safe file replacement](catalog/rust/storage/records/snapshots/publish_bytes.rs) and an [egui theme](catalog/rust/ui/egui/theme/workbench_style.rs).

```sh
flatcode --find "single background worker" --find "atomic file write" --find "workbench style"
```

The worker handles admission, waiting-job cancellation and shutdown. The studio decides what a proof contains, how to report progress and what to recover after a restart. A worker ticket belongs to one running worker. Give each proof its own durable ID.

```sh
flatcode search graphs
flatcode search topological_sort
flatcode search ActionEmphasis
flatcode search --type BTreeMap graphs
flatcode search --uses dependency_layers affected_consumers
flatcode select data.rebuild_plan
```

`--uses` finds components that require **all** named modules, including nested dependencies. The smallest matches come first. Here `data.rebuild_plan` combines both operations. Suggestions are optional. Check assumptions before assembly, reuse the component checks and test your own decisions, boundaries and integration.

An exact public type name such as `ActionEmphasis` goes straight to its defining module when there is only one. Use `--type` to find interfaces that mention a name. Verify type compatibility in the caller.

For a task description, `find` returns a short brief with imports. Use `explore` to browse folders and `inspect` for full details. Search and selection support `--json`.

Filters narrow the available implementations. `--completion` takes `sync` or `async`. Where a contract declares a cutoff, `--boundary` takes `inclusive` or `exclusive`. For arithmetic overflow, use `--overflow` with `reject`, `saturate` or `return_none`. A missing declaration never matches a requested rule. `--proof` requires an available formal check on the selected function itself. [Run the check](#check-a-formal-guarantee) to obtain evidence.

Use Rust directly for everyday operations such as splitting a list or counting pages with `div_ceil`. Search the [development catalog](catalog/rust/README.md) for the larger operation. For example, `data.current_ranked_page` resolves revisions, filters the current records, ranks them and returns a page and total. The caller decides which orders are visible and what makes an order urgent.

Use `search --modules` to compare more choices and `brief` to read one by ID. Use `preview` for a single file’s source and tests, or `--json` on search for the folder, pinned dependencies and required checks. A result marked `unresolved` needs a decision.

```sh
cargo run --locked -- find "latest revision top scores per group"
cargo run --locked -- catalog --folder ui/egui
cargo run --locked -- search --modules --limit 3 "paginate latest records by score"
cargo run --locked -- brief data.current_ranked_page
cargo run --locked -- verify data.current_ranked_page
cargo run --locked -- assemble data.current_ranked_page ../orders --with backend.debounce
cargo run --locked -- replay ../orders
```

`verify` runs local checks in a temporary directory and names the behaviors tested. Assembly includes each required module and its tests once. Use the resulting `app_components` library as a Cargo path dependency. It has its own workspace. If you put it in `parts/` under a Cargo workspace, include `"parts"` in the parent’s `[workspace]` list of `exclude` paths. Leave the library untouched for replay. Assembly prints imports for your selections. The JSON field `import` gives the same line per module. Review egui controls in context.

Replay checks the locked contract, source, tests and attached proof specification of every module. Assembly and replay accept `.flatcode/snippets.lock` files up to 512 MiB. Reassemble older module libraries that lack these fingerprints in a fresh directory.

### Hand off a feature

For a larger project, the architect can assemble one library, wire it into the project and give each agent its handoff alongside the task and caller types. Some handoffs include a runnable example. Use it to check the calling convention, then test the project’s own rules with data that makes each rule affect the result.

```sh
flatcode assemble backend.tracked_worker ../parts --with data.page_range
flatcode handoff ../parts backend.tracked_worker
flatcode handoff ../parts data.page_range
```

The dispatch agent decides which parcels to accept. The [tracked worker](catalog/rust/backend/scheduling/dispatch/tracked_worker.rs) handles queueing and cancellation and keeps the latest progress or outcome in memory. A second agent decides which parcels belong on the manifest and uses the page boundaries. The architect checks that a failed delivery label never takes a place on a page.

`handoff` checks the library against its lock and prints only the requested selections. It neither assigns permissions nor reruns tests. Give each agent the [shared contract and its own assignment](docs/design/development-lifecycle.md#slots-and-scheduling), then replay the library and test the combined application.

### Show a queue or search results

```sh
flatcode assemble ui.egui.job_monitor ../parts --with ui.egui.record_browser
flatcode handoff ../parts ui.egui.job_monitor ui.egui.record_browser
```

Hand off the selected features together. The [monitor](catalog/rust/ui/egui/feedback/job_monitor.rs) exports the [job board](catalog/rust/backend/scheduling/dispatch/job_board.rs) and its status type. Choose keys, validation, progress units and a policy for retiring completed jobs in the caller. The waiting limit excludes the active job. History grows until the caller forgets terminal entries.

The [browser](catalog/rust/ui/egui/results/record_browser.rs) exports its index. The caller chooses which fields to index and handles actions on the selected record.

### Edit an ordered collection

```sh
flatcode assemble ui.egui.collection_editor ../inventory-parts
flatcode handoff ../inventory-parts ui.egui.collection_editor
```

Give the UI agent the complete [collection editor](catalog/rust/ui/egui/results/collection_editor.rs). It brings the filter, draft inspector, reorder controls and removal confirmation. Use its `session` directly for model actions. Choose [the session alone](catalog/rust/data/records/editing/edit_session.rs) for a headless client.

Use your own record names, fields and validation. Say whether to reject or normalize input. Validate before inserting, persist committed rows and check for an unapplied draft before closing.

### Save edits without blocking the editor

```sh
flatcode assemble ui.egui.save_workspace ../editor-parts --with storage.save_session
flatcode handoff ../editor-parts storage.save_session
flatcode handoff ../editor-parts ui.egui.save_workspace
```

The [save session](catalog/rust/storage/journal/files/save_session.rs) runs one journal commit at a time on a dedicated worker. Open the store and read the draft before starting the session. The [egui workspace](catalog/rust/ui/egui/workspace/save_workspace.rs) supplies the save button, shortcut, retry and status. Start the native window with `save_workspace::desktop_viewport()`. Put window actions in the `actions` callback and fields in `edit`. Both report changes to the draft. The caller turns that draft into a batch of record changes.

An edit made during a successful save remains unsaved. Keep the draft after a failure. Correct a rejected batch and retry, or reopen the journal if a write left the outcome uncertain. The host decides when to close. Call `finish()` off the UI thread to wait for accepted work and check the result.

### Keep business rules in the caller

Run `flatcode get backend.time_window --out src/inspection.rs`. Declare the module and give the operation a business name.

```rust
mod inspection;
use inspection::within_window as inside_inspection_window;

fn can_assign(scheduled_minute: u64, current_minute: u64, inspector_available: bool) -> bool {
    inspector_available && inside_inspection_window(scheduled_minute, current_minute, 15)
}
```

The template checks an inclusive interval on one clock. [Two callers](tests/scenarios/callers.rs) use the same code for inspections in minutes and delivery retries in milliseconds. Each owns its data, units, decisions and acceptance tests. Where units affect the calculation, follow the contract. For example, `data.counter_rates` converts milliseconds to rates per second.

A Rust alias leaves the checked source unchanged. For a custom implementation, edit a copy and run fresh checks. The original evidence covers only the original mechanism.

For a repeatable search measurement, build with `cargo build --locked --release` and run `python3 tools/benchmark_search.py target/release/flatcode`. It reports first and top-three hits on saved queries and CLI latency including startup. Add `--corpus tests/fixtures/coverage.tsv` to score alternative designs. Each row lists acceptable IDs or `-` for a known gap. A missing capability and a missed search result count separately.

An optional [Graphify experiment](tools/graphify_search.py) finds the module that defines a public Rust type. Run `graphify update .` in a scratch copy of `catalog/rust` with [Graphify](https://github.com/Graphify-Labs/graphify) 0.9.131. From the repo, try `python3 tools/graphify_search.py target/release/flatcode /path/to/graphify-out/graph.json ActionEmphasis`. The tool checks the declaration against `preview`. Plain phrases and ambiguous names use regular search.

For agent-written Rust, `flatcode fix billing.rs --with data.page_range` prints a proposed revision. It checks one module in an isolated temporary crate with the selected `app_components` imports. Omit `--with` for standard-library code. Only machine-applicable Clippy insertions of `#[must_use]` are supported. The command leaves the input untouched. Review the output and run the consuming project’s tests and lints before accepting it.

### Check a formal guarantee

`verify` runs the module’s Rust tests. For three modules, `prove` also lets you check a mathematical statement about the Rust function. It requires a trusted local [Verus release 0.2026.12.13.c2ee748](https://github.com/verus-lang/verus/releases/tag/release%2F0.2026.12.13.c2ee748) on `PATH` and Rust 1.100.1.

```sh
cargo build --locked
target/debug/flatcode prove data.page_range
target/debug/flatcode prove data.page_range ../orders
python3 tools/check_proofs.py target/debug/flatcode
```

The second proof command checks the copy in the orders project assembled above. Flatcode matches the locked files against the embedded source and verification unit before running Verus. The JSON result includes the postconditions, source hashes, verifier version and target. A missing tool, stale input or incomplete check fails the command.

The script checks clipped page bounds, inclusive time windows and the next periodic deadline, including overflow. It then introduces one bug in each temporary copy and requires Verus to reject it. These proofs cover individual functions under Verus’s library specifications. The application still needs tests for decisions such as which orders belong on the page. Local results do not certify registry packages.

### Try the job example

On macOS or Linux, fetch dependencies once and choose a new directory. Assembly uses cached dependencies and a temporary workspace on the same filesystem as the destination.

```sh
cargo fetch --locked
cargo run --locked -- search "egui desktop job dashboard"
cargo run --locked -- search --details job.egui
cargo run --locked -- brief job.egui
cargo run --locked -- assemble job.egui ../dispatch
cargo run --locked -- replay ../dispatch
cargo run --locked --manifest-path ../dispatch/Cargo.toml -- --demo
```

The demo accepts dispatch at or after the scheduled instant. A future job or a full queue requires an explicit retry. Only the job examples expose optional settings such as `eligibility.window` through `brief`. Use `job.runner` for a headless example or `job.service` for the command service.

Flatcode checks the selected parts, runs the project tests and creates a Git commit with ordinary Rust files, `.flatcode/snippets.lock` and local results. The evidence lists executed checks and any outstanding visual review. Replay rebuilds from embedded sources with isolated Cargo settings. It reports drift and leaves edits untouched. It checks the original snapshot only.

### Check a calculation

Inspect the contract or print the generated Rust. Change the four names to match the business.

```sh
cargo run --locked -- inspect numeric.floor_div
cargo run --locked -- preview numeric.floor_div
cargo run --locked -- preview numeric.floor_div full_boxes units box_size boxes
cargo run --locked --example job_runner
cargo test --locked --example job_runner
```

The CLI also accepts `'full_boxes(units, box_size) -> boxes'` as one argument. For the job list, it reports when it recovers default names from a repeated package ID or a consistent numeric example. Explicit names are preserved. Job windows accept equivalent forms like `--window-ms 45_000` and `--window-ms=45s`.

With `z3` on your path, run the protected checks for the embedded fixture. The verifier compiles and tests the generated Rust in a temporary directory. Z3 checks both bounds for mathematical division over the declared input range. The Rust tests give sampled evidence. If Z3 is unavailable, verification reports `Unsupported` and fails.

```sh
cargo run --locked -- verify numeric.floor_div@1.0.0
cargo run --locked -- assemble numeric.floor_div ../pages
cargo run --locked -- registry candidate numeric.floor_div ../candidate.json
cargo run --locked -- registry rerun numeric.floor_div ../candidate.json ../rerun.json
```

The last two commands record a local candidate and a fresh consumer run. `registry reuse` requires the exact independently approved release. A normal development build has no approval and rejects reuse. See [evidence and remaining project checks](docs/design/verification.md#registry-cicd-and-downstream-evidence-reuse).

### Share registry checks

A trusted Flatcode build can reuse a signed receipt for one catalog module and its prerequisites. Keep the two signature files beside the receipt. Run the built binary directly on macOS or Linux.

```sh
flatcode registry reuse data.page_range pages.json
# Or run the embedded checks yourself and keep a separate receipt.
flatcode registry rerun data.page_range pages.json local.json
```

Reuse verifies both signatures and matches the embedded code, contracts, examples, dependencies, build settings, platform and installed tools. Installation paths can differ. You still need compatible tools, including Verus for a declared proof. A mismatch blocks reuse. Your app owns its bindings, integration, acceptance tests and visual reviews.

[Preparing a signed receipt](docs/workflow.md#registry-cicd-and-consumer-choice) requires separate producer and reviewer keys. Default development builds can produce candidates and rerun checks. They have no signing authorities configured.

### Plan catalog checks

`cargo run --locked -- impact data.page_range` previews a change to one module. Each wave groups checks that can run together. For actual edits, save the embedded catalog inputs before editing and rebuild to compare.

```sh
cargo run --locked -- impact --snapshot > /tmp/flatcode-before.json
# Edit the catalog, then compare with the saved snapshot.
cargo run --locked -- impact --since /tmp/flatcode-before.json --json
```

The plan lists changed modules and their consumers, tests, declared proofs and benchmarks. A shared validation setup change schedules every module. Without a snapshot or module ID, `impact` plans the full catalog.

Add `--run` to check the selection locally. For example, `cargo run --locked -- impact --run data.page_range` builds the affected modules and their prerequisites together in one temporary project. It runs the tests, documentation examples and declared Verus proofs. The waves describe dependency order. Cargo runs one combined suite so shared helpers compile once.

Use `--json` to see the exact tests, proof reports, extra prerequisites and pending visual reviews. An empty selection reports `no_work`. A missing verifier, failed check or unsupported benchmark blocks success. The catalog currently declares no module benchmarks.

For repeated local checks on macOS or Linux, run the built binary directly. Cargo can inject loader paths that the reuse check rejects.

```sh
cargo build --release --locked
target/release/flatcode impact --reuse --json backend.bounded_queue
```

The first run returns `checked`. Repeat it to get `reused` if the entire selected build still matches, including prerequisites, tests, proof obligations, dependency sources, tools and environment. A mismatch runs the suite again. A failed attempt invalidates the previous result. Use `--run` for a fresh check that clears the entry.

The disposable cache in `~/.flatcode/cache/impact-v1` trusts your local account. Keep running `./check`. Local evidence cannot approve a registry release, satisfy application checks or close visual reviews.

### Repository checks

Run the [repository checks](docs/workflow.md#direct-pushes-through-mvp) with Node and Python installed. Run `verify` separately for the solver result.

```sh
./check
```

Through the MVP, reference an issue and [check the outgoing commit on `main`](docs/workflow.md#direct-pushes-through-mvp). Hosted CI is available on demand. See [repository law](AGENTS.md) and the [review workflow](docs/workflow.md#frontier-review).

## Layout

We are starting with Rust so Flatcode can eventually build its own harness. The core stays language-neutral. Models, tools and interfaces can change independently of the engine.

| Start here | Responsibility |
| --- | --- |
| [Domain](src/domain/README.md) | Pure model, constraints and evidence |
| [Application](src/application/README.md) | Use cases, orchestration and outbound ports |
| [Adapters](src/adapters/README.md) | Rust, verification, measurement and storage tools |
| [Interfaces](src/interfaces/README.md) | CLI and future clients, wired in [the composition root](src/main.rs) |
| [Registry](registry/README.md) | Reusable packages by target language |
| [Documentation](docs/README.md) | [Scope](docs/scope.md), [design decisions](docs/design/README.md) and contributor guides |

## License

Flatcode is currently proprietary software. Copyright (C) 2026 Kevin Monaghan. All rights reserved. See [LICENSE](LICENSE) for the terms; third-party materials remain under their own licenses.

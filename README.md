![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Write the architecture once. Generate an ordinary Rust project.** An architect names the business records, picks service patterns and describes how they fit together. Flatcode resolves the components, writes their Rust and tests, and updates only the files that changed.

A small model can learn how to use a few tools while the catalog grows independently. The blueprint describes the architecture. Flatcode supplies the selected implementations and their checks. The model needs only the interfaces and business rules for its assignment.

The [assignment helper](docs/design/architecture-model.md#navigate-a-generated-project) can suggest a few relevant components before the architect writes the blueprint. The project index connects the blueprint to the current Rust files. An [optional SQLite cache](docs/design/architecture-model.md#navigate-a-generated-project) speeds up repeated lookups in each checkout.

What might break if we change when a job is ready to print? [`flatcode context ready_to_print`](docs/design/architecture-model.md#navigate-a-generated-project) gives an agent the rule, current code, likely callers and tests in one lookup. Start with `flatcode find "cancelled orders are still being shipped"` if you only know the symptom. For a known snippet, `flatcode find data.latest_by_key@0.1.0` lists generated call sites and flags possible handwritten uses, saving repeated `grep` searches.

For a focused repair, [`flatcode edit NAME`](docs/design/architecture-model.md#navigate-a-generated-project) returns the function and its version. Add `--tests src/billing/tests.rs` to include helper signatures and test names. The coder can return just a new function body and new tests. Flatcode checks each file version before writing.

The [workflow handoff](docs/design/architecture-model.md#hand-off-a-workflow-result) can wire the generated code first, so the model writes business rules against the processed records. The application owns its business decisions. There is no Flatcode runtime dependency or model call during generation.

**[Proof of concept](docs/proof-of-concept.md)** — In a supervised cold-chain trial both libraries passed 18 independent checks. With Flatcode, Muse used 32% fewer output tokens for maintenance. It needed a restart during the build and its tests caught one fewer planted fault.

## Development

Install from this checkout with Rust 1.100.1. Start in a new directory.

```sh
cargo install --path . --locked --bin flatcode
mkdir dispatch && cd dispatch
flatcode apply --help > blueprint.toml
flatcode apply blueprint.toml --out .
```

The starter is an editable [dispatch workflow](examples/blueprints/dispatch.toml). For larger designs, describe a feature once and let Flatcode supply its services. Here’s the core of the [purchase order blueprint](examples/blueprints/orders.toml).

```toml
[features.orders]
architecture = "versioned_repository"
record = "PurchaseOrder"
capabilities = ["search", "history", "change_tracking"]
text = ["reference", "supplier"]

[features.dispatch]
architecture = "dependency_scheduler"
from = "orders.current"
policy = "ready_to_ship"
```

The repository selects the latest revision per ID, indexes the two named fields and groups earlier revisions for comparison. Dispatch uses the same selection rule. The application supplies the order history and decides which orders can ship.

```toml
[policies.ready_to_ship]
input = "PurchaseOrder"
returns = "bool"
intent = "Release paid orders unless cancelled."
```

Intent goes in the generated guide. The starter excludes every order until the application implements `src/policies/ready_to_ship.rs`.

```rust
use crate::domain::PurchaseOrder;

pub fn ready_to_ship(order: &PurchaseOrder) -> bool {
    order.paid && !order.cancelled
}
```

The first apply prints the workflow call and saves it in `src/lib.rs`. Later applies summarize changes. Keep the source alive while reading results. Wire inputs in `src/main.rs`, keep calculations in business-named modules and write your own application tests. Edit the blueprint to change the architecture. Preview is optional.

To expose a public business module, put `exports = ["credits"]` above the first blueprint table. Flatcode registers it in `src/lib.rs`. You own `src/credits.rs` and its tests.

```sh
flatcode apply blueprint.toml --out . --preview
flatcode apply blueprint.toml --out .
cargo test --locked
cargo bench --bench workloads
```

Use `--reuse` to opt into [local scaffold evidence](docs/design/architecture-model.md#applying-a-blueprint) on identical inputs. Keep `.flatcode.json` in Git. Flatcode creates the entry point and policy files once. It preserves them when regenerating, even if you remove a policy from the design. Local edits to managed files block the update. [See ownership and validation](docs/design/architecture-model.md#applying-a-blueprint).

## Hand off the design

The architect can give each business module a responsibility and concrete acceptance conditions. For example, the print shop schedules job 9 before job 1. Its unpriced report still has to list job 1 first.

```toml
[contracts.costing]
responsibility = "Price scheduled jobs and report missing quotes."
checks.unpriced = { kind = "example", ensures = "Sort missing prices by ID.", given = [[9], [1]], expected = [1, 9] }
```

The [print shop](examples/blueprints/pressroom.toml) also declares a [scheduled total](docs/design/architecture-model.md#scheduled-totals). Flatcode connects jobs that can run to agreed, accepted quotes. A blocked job never reaches the pricing rule. The worker gets one calculation from `flatcode task costing`.

```rust
pub fn price_job(copies: u64, cents_per_pack: u64) -> u64 {
    let packs = copies.div_ceil(50);
    let full_price = packs.min(2).saturating_mul(cents_per_pack);
    let discounted_rate = cents_per_pack - cents_per_pack / 4;
    full_price.saturating_add(packs.saturating_sub(2).saturating_mul(discounted_rate))
}
```

The architect owns the full plan. Flatcode creates `src/costing.rs` once and puts the checks beside the workflow guide in `src/lib.rs`. The architect keeps an independent copy of the plan and its [executable checks](examples/blueprints/checks/costing.rs). After implementation, the reviewer runs `flatcode verify approved/blueprint.toml --out app` on trusted code. [How verification works](docs/design/architecture-model.md#application-contracts)

### Find one assignment or call

Run these in the directory with `blueprint.toml`. For the [print shop](examples/blueprints/pressroom.toml), add `--plan examples/blueprints/pressroom.toml` from this checkout.

```sh
flatcode task                  # List application-owned assignments
flatcode task ready_to_print   # File, business rule, signature, fields and callers
flatcode show                  # List generated names
flatcode show plan_production  # Adapter, call and result fields
```

Before generation, both commands read the design. Inside the generated project, `flatcode show NAME` also inspects current source. Use `--plan FILE` for the design alone. [Train a small model to choose the next command](docs/design/development-lifecycle.md#train-tool-selection).

## What to tell your coding agent

In Codex, use [`$flatcode-architect`](.agents/skills/flatcode-architect/SKILL.md) to build an application or [`$flatcode-author`](.agents/skills/flatcode-author/SKILL.md) to extend the Rust catalog. For other agents, start with this prompt.

> As architect, read the full plan and checks. Give an implementer one owned rule, its signature, boundaries and a public test case. If you are designing the blueprint, start with `flatcode apply --help` for a working design or `flatcode apply --capabilities` for the JSON vocabulary. Write one blueprint. Use features for common designs and named workflow steps for finer control. Apply once, implement the policies and test the public behavior independently. Keep generated files intact. Summarize once at the end.

[Blueprint vocabulary](docs/design/architecture-model.md#blueprint-vocabulary) · [Multiple workflows](examples/blueprints/fulfillment.toml) · [Revision disagreements](examples/blueprints/receiving.toml)

## What we are trying to achieve

| Goal | How to judge it |
| --- | --- |
| Frontier-quality Rust from smaller models | Can a maintainer explain, test and change the rules without rewriting the generated structure? |
| Fewer output tokens | Does one blueprint replace repeated searches, imports and wiring across the life of the project? |
| Less duplicated validation | Can projects reuse the checks and evidence appropriate to their inputs and still catch integration mistakes? |

This is an experimental Rust MVP. For a single file, try `flatcode get backend.sync_bounded_queue`. The Rust [catalog](catalog/rust/README.md) contains development components with tests. [Registry publication](docs/design/snippets.md#registry-publication) requires separate review and evidence. Project certification and model-quality comparisons are separate from scaffold checks.

[Build plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp) · [Design](docs/design/README.md) · [License](LICENSE)

Copyright © 2026 Kevin Monaghan · [Flatcode Source-Available License](LICENSE)

You can use, modify and share Flatcode for free, and sell the apps you build with it. Selling Flatcode or its catalogs, or charging for hosted access to either, requires written permission. Third-party materials keep their own licenses.

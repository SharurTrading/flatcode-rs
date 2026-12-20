![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Write the architecture once. Generate an ordinary Rust project.** An architect names the business records, picks service patterns and describes how they fit together. Flatcode resolves the components, writes their Rust and tests, and updates only the files that changed.

The application owns its business decisions. There is no Flatcode runtime dependency or model call during generation.

## Development

Install from this checkout with Rust 1.100.1. Start in a new directory.

```sh
cargo install --path . --locked --bin flatcode
mkdir dispatch && cd dispatch
flatcode apply --help > blueprint.toml
flatcode apply blueprint.toml --out .
```

The help output is a working [dispatch blueprint](examples/blueprints/dispatch.toml). It selects the current revision of every work order once, then uses that snapshot for both search and scheduling.

```toml
[services.dispatch_waves]
pattern = "schedule"
from = "current_orders"
requires = "prerequisites"
policy = "ready_for_dispatch"

[workflows.prepare_dispatch]
source = "OrderBook"
services = ["find_orders", "dispatch_waves"]
result = "DispatchBoard"
```

A dispatcher needs to find cancelled orders without assigning work to them. Put that decision in `src/policies/ready_for_dispatch.rs`. A new policy excludes everything until you fill it in.

```rust
use crate::domain::WorkOrder;

pub fn ready_for_dispatch(order: &WorkOrder) -> bool {
    !order.cancelled
}
```

Use the workflow call printed by `apply` and saved in `src/lib.rs`. Keep the source alive while reading results. Wire inputs in `src/main.rs`, keep calculations in business-named modules and write your own application tests. Edit the blueprint to change the architecture. Preview is optional.

```sh
flatcode apply blueprint.toml --out . --preview
flatcode apply blueprint.toml --out .
cargo test --locked
cargo bench --bench workloads
```

Keep `.flatcode.json` in Git. Flatcode creates the entry point and policy files once. It preserves them when regenerating, even if you remove a policy from the design. Local edits to managed files block the update. [See ownership and validation](docs/design/architecture-model.md#applying-a-blueprint).

## What to tell your coding agent

> Start from `flatcode apply --help`. Sketch the business rules and use the project's vocabulary. Write one TOML blueprint. Keep only the features you need. Share selections using `from`. Apply once and use the printed guide. Fill policies, put business logic in named modules and test it through the public API. Keep generated code and checks intact. Summarize the result and any gaps once.

[Blueprint vocabulary](docs/design/architecture-model.md#blueprint-vocabulary) · [Revision disagreements](examples/blueprints/receiving.toml) · [What we tested](docs/proof-of-concept.md)

## What we are trying to achieve

| Goal | How to judge it |
| --- | --- |
| Frontier-quality Rust from smaller models | Can a maintainer explain, test and change the rules without rewriting the generated structure? |
| Fewer output tokens | Does one blueprint replace repeated searches, imports and wiring across the life of the project? |
| Less duplicated validation | Can projects reuse the checks and evidence appropriate to their inputs and still catch integration mistakes? |

This is an experimental Rust MVP. The earlier single-file command `flatcode get` remains available. The [catalog](catalog/rust/README.md) contains development fixtures. Project certification and model-quality comparisons are separate from scaffold checks.

[Build plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp) · [Design](docs/design/README.md) · [License](LICENSE)

Copyright (C) 2026 Kevin Monaghan. All rights reserved. Flatcode is proprietary software. Third-party materials retain their own licenses.

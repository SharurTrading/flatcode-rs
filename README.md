![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Flatcode turns an architecture blueprint into a Rust project with tests.** A human or AI architect describes the data and how it flows. Flatcode connects reusable components and writes ordinary Rust files. A coding model fills in the business rules.

For example, a dispatch app needs to find the latest version of each order, search by crew and schedule work in the right order. Flatcode supplies those pieces. Your team decides whether a cancelled order can still ship.

The experiment is simple. Can a small local model produce code a human engineer would be happy to maintain if it can use a growing library of tested components without memorising them?

[Proof of concept](docs/proof-of-concept.md) · [Example blueprints](examples/blueprints/) · [Rust catalog](catalog/rust/README.md)

## What we are trying to achieve

| Goal | How Flatcode helps |
| --- | --- |
| Better code from smaller models | Reuse readable Rust with named tests and give the model one business decision at a time. |
| Fewer output tokens | Describe the architecture once and generate the repeated code that connects it. |
| Less duplicated validation | Share component checks and their results so teams can focus on integration and business rules. |

Can a small model keep a complex system maintainable? In the [warehouse trial](docs/proof-of-concept.md#did-it-help-the-coder), an architect split the work into modules and Muse implemented each one. The resulting tests caught 10 of 10 planted faults, up from 6 in earlier runs. A separate overbooking fault still slipped through.

## Quick start

From this checkout with Rust 1.100.1, generate the [dispatch example](examples/blueprints/dispatch.toml). Generation runs locally without a model. The app has no Flatcode runtime dependency.

```sh
cargo install --path . --locked --bin flatcode
mkdir dispatch && cd dispatch
flatcode apply --help > blueprint.toml
flatcode apply blueprint.toml --out .
flatcode task ready_for_dispatch
cargo test --locked
```

The starter blocks every order until you define the rule in `src/policies/ready_for_dispatch.rs`. If the only requirement is to exclude cancelled orders, the file becomes this simple.

```rust
use crate::domain::WorkOrder;

pub fn ready_for_dispatch(order: &WorkOrder) -> bool {
    !order.cancelled
}
```

Test both outcomes. To change the architecture, edit `blueprint.toml` and rerun `flatcode apply blueprint.toml --out .`. Flatcode preserves your policy and stops if you edited a managed file. Keep `.flatcode.json` in Git.

## What to tell your coding agent

> Sketch the business rules and acceptance cases first. Use business names in the blueprint. Generate the project, implement the assigned rules and test the public behaviour independently.

For a [warehouse reservation](examples/blueprints/warehouse.toml), the architect specifies what should happen when someone orders four units and only three remain. Flatcode generates the function signature, a [coding assignment](docs/design/architecture-model.md#assign-a-business-rule) and a test that calls the real function.

The [project index](docs/design/architecture-model.md#navigate-a-generated-project) connects the blueprint to current source. Instead of repeated `grep` searches, try `flatcode context ready_for_dispatch` for the code, callers and related tests. An optional SQLite cache speeds up repeat lookups.

When selecting components, agents see [which checks passed](docs/design/evaluation.md#catalog-snapshot) and whether the results are stale. A component result cannot certify the finished app.

[Architect skill](.agents/skills/flatcode-architect/SKILL.md) · [Author skill](.agents/skills/flatcode-author/SKILL.md) · [Blueprint reference](docs/design/architecture-model.md#blueprint-vocabulary) · [Development plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp)

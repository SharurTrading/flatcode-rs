![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Flatcode turns an architecture blueprint into a Rust project with tests.** A human or AI architect describes the data and how it flows. Flatcode connects reusable components and writes ordinary Rust files. A coding model fills in the business rules.

For example, a dispatch app needs to find the latest version of each order, search by crew and schedule work in the right order. Flatcode supplies those pieces. Your team decides whether a cancelled order can still ship.

The experiment is simple. Can a small local model produce code a human engineer would be happy to maintain if it can use a growing library of tested components without memorising them?

[Proof of concept](docs/proof-of-concept.md) · [Example blueprints](examples/blueprints/) · Rust [catalog](catalog/rust/README.md)

## What we are trying to achieve

| Goal | How Flatcode helps |
| --- | --- |
| Code a person can read | Related business rules share one file, named by the architect. Generated code handles parsing, storage and rollback. |
| Building blocks you can trust | Reuse components with named tests. Some also have property checks or formal proofs. |
| Tests that catch mistakes | Name every command your examples never show being accepted or refused. |

Speed and token use matter less. A local model can afford a second attempt, but a person still has to trust the result.

In the latest [side-by-side trial](docs/proof-of-concept.md#does-it-help-the-same-model), local Muse built the same grants app with and without Flatcode. Both passed all 77 hidden checks. With Flatcode, a later change added one 34-line file and left every other command untouched. Working alone, Muse kept everything in one 653-line file. Both apps’ own tests missed half of the faults we planted, so we have since made Flatcode point out missing examples. On a [larger app](docs/proof-of-concept.md#does-it-hold-up-on-a-larger-app), Flatcode’s first attempt did not compile. After fixes, its tests caught 10 of 12 planted faults, against 7 for Muse alone.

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

Try `flatcode context ready_for_dispatch` for the code, callers and related tests from the [project index](docs/design/architecture-model.md#navigate-a-generated-project). Component checks cannot certify the finished app.

[Architect skill](.agents/skills/flatcode-architect/SKILL.md) · [Author skill](.agents/skills/flatcode-author/SKILL.md) · [Blueprint reference](docs/design/architecture-model.md#blueprint-vocabulary) · [Development plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp)

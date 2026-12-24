![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Flatcode turns an architecture blueprint into a Rust project with tests.** A human or AI architect describes the data and how it flows. Flatcode connects reusable components and writes ordinary Rust files. A coding model fills in the business rules.

For example, a dispatch app needs to find the latest version of each order, search by crew and schedule work in the right order. Flatcode supplies those pieces. Your team decides whether a cancelled order can still ship.

The experiment is simple. Can a small local model produce code a human engineer would be happy to maintain if it can use a growing library of tested components without memorising them?

[Proof of concept](docs/proof-of-concept.md) · [Example blueprint](examples/toolshed/blueprint.toml) · Rust [catalog](catalog/rust/README.md)

## What we are trying to achieve

| Goal | How Flatcode helps |
| --- | --- |
| Code a person can read | The architect lays out folders and files as in any Rust repository. Generated code handles parsing, storage and rollback. |
| Building blocks you can trust | Reuse components with named tests. Some also have property checks or formal proofs. |
| Code that does not crash or hang | Generated apps cannot use `unwrap`, `panic!`, unchecked arithmetic or endless loops. `flatcode verify` refuses them. |
| Tests that catch mistakes | The architect writes the tests and the coder cannot change them. Flatcode names every command your examples never show being accepted or refused. |

Speed and token use matter less. A local model can afford a second attempt, but a person still has to trust the result.

The best results come from an architect who [delegates one section at a time](docs/proof-of-concept.md#what-we-learned). In the [latest trial](docs/proof-of-concept.md#where-we-are), Claude planned an equipment hire shop and local Muse wrote the code. The app passed all 59 hidden checks, then all 64 after a later change. Its own tests caught 12 of the 13 faults we planted. This was one run with no comparison.

Given the types, signatures and tests, Muse also [handled](docs/design/evaluation.md#what-muse-can-write) borrowing, traits, threads and `async`. Its code still needs reading, because the tests missed some mistakes. [Next](docs/proof-of-concept.md#whats-next) we will simplify the tools and try an app that needs `async`.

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

## Use a local model as the coder

Claude Code, Codex and Antigravity can plan the work and hand the coding to a model on your own computer. Our [tool](tools/muse_coder.py) starts Muse when it is first needed, runs up to four coders at once and unloads it after 15 idle minutes. Coders can change only the files they are given, and the architect gets the diff to review.

```sh
claude mcp add --scope user muse -- python3 "$PWD/tools/muse_coder.py"
codex mcp add muse -- python3 "$PWD/tools/muse_coder.py"
```

In Codex, also set `tool_timeout_sec = 1800` under `[mcp_servers.muse]`, because its default limit is one minute. The tool expects the [model files and settings](docs/design/evaluation.md#local-settings-for-handler-work) from our tests. The tool tells the app to use Muse only when you ask, for example “Plan this change and give the coding to Muse.”

Every assignment is saved to `~/.local/share/muse-coder/assignments.jsonl` on your computer. Each line holds the request, the diff or error, the time taken and any edits the architect made to those files since the last assignment. The log contains your code, so keep it private.

## What to tell your coding agent

> Sketch the business rules and acceptance cases first. Use business names in the blueprint. Generate the project, implement the assigned rules and test the public behaviour independently.

For an app that takes commands and changes records, copy the [tool shed blueprint](examples/toolshed/blueprint.toml). It sets out the folders, rules, shared functions and tests. Flatcode generates the project and a [coding assignment](docs/design/architecture-model.md#wire-commands-to-handlers) for each rule.

Try `flatcode context ready_for_dispatch` for the code, callers and related tests from the [project index](docs/design/architecture-model.md#navigate-a-generated-project). Component checks cannot certify the finished app.

[Architect skill](.agents/skills/flatcode-architect/SKILL.md) · [Coder skill](.agents/skills/flatcode-coder/SKILL.md) · [Author skill](.agents/skills/flatcode-author/SKILL.md) · [Blueprint reference](docs/design/architecture-model.md#blueprint-vocabulary) · [Development plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp)

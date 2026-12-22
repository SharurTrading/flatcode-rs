# Interfaces

> Inbound entry points for Flatcode.

The `interfaces` layer is the inbound side of Flatcode: entry points that drive the application layer. The command-line interface is the first entry point.

## What it owns

- [`flatcode apply`](cli.rs) for compiling and updating projects from one [blueprint](../../docs/design/architecture-model.md#blueprint-vocabulary)
- [`flatcode task` and `flatcode show`](navigation.rs) for reading assignments and generated interfaces
- [Project navigation](project_map.rs) for [source and tests](project_context.rs), [dependency tracing](project_trace.rs), [file changes and diagnostics](project_diagnostics.rs)
- [`flatcode verify`](cli.rs) for checking an application against an independent plan
- The [stage session](stage.rs) for an in-process exchange with a layout agent and a checked delivery to a business agent
- [`flatcode get`](cli.rs) for requesting one checked file by feature or engineering name
- [`flatcode-dev`](maintainer.rs) for catalog maintenance, assembly, handoffs, replay and evidence checks

## What it does not own

- MCP, the native GUI and the native small-model harness are deferred.
- Interfaces depend on the application API and public domain types, never on concrete adapters; a composition root wires adapters.
- Agents that use the harness receive language idioms, snippets, contracts and validation requirements through the harness API, not through [AGENTS.md](../../AGENTS.md) or the [Rust idioms and patterns review guide](../../docs/rust-idioms-and-patterns-review.md).

## Related documents

- [Application layer](../application/README.md)
- [Repository README](../../README.md)
- [AGENTS.md](../../AGENTS.md)

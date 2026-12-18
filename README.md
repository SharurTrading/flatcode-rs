# Flatcode

> An architecture-first, verification-driven software synthesis engine for small local coding models.

Flatcode lets small local models build and change software by selecting, configuring and composing verified snippets, while deterministic tooling owns architecture, context, source transformation and verification.

## Status

> [!IMPORTANT]
> Flatcode is an initial scaffold. Only the inbound `interfaces` layer is wired into the crate; `domain`, `application` and `adapters` are reserved module boundaries described by their READMEs.

The crate shell and CLI option handling exist. Deferred until the engine has a working core: inference, the native harness, MCP and the GUI. The engine is intended to be usable without any of them.

## Repository law

[AGENTS.md](AGENTS.md) governs development of Flatcode and is the canonical home of the repository's laws. Agents that use the harness are governed by the harness API, not by `AGENTS.md`; their language idioms, snippets, contracts and validation requirements come through that API.

| Law | ID | Covers |
| --- | --- | --- |
| [Law 1](AGENTS.md#law-1--rust-idioms-and-patterns-style-idioms) | `STYLE-IDIOMS` | All Rust code and Rust snippets follow [the Rust idioms and patterns review guide](docs/rust-idioms-and-patterns-review.md). |
| [Law 2](AGENTS.md#law-2--validation-travels-with-the-snippet-law-validation) | `LAW-VALIDATION` | Validation travels with the snippet. |
| [Law 3](AGENTS.md#law-3--dependency-direction-law-layers) | `LAW-LAYERS` | Dependencies point inward through `domain`, `application`, `adapters` and `interfaces`. |

## Layout

| Path | Responsibility |
| --- | --- |
| [`src/domain/`](src/domain/README.md) | Pure, language-neutral model and invariants: architecture, snippets, validation, slots and symbols |
| [`src/application/`](src/application/README.md) | Use cases and outbound ports: editing, verification, transactions and context |
| [`src/adapters/`](src/adapters/README.md) | Outbound implementations: Rust indexing and AST editing, and verifier tool adapters |
| [`src/interfaces/`](src/interfaces/README.md) | Inbound interfaces; currently the CLI |
| [`src/main.rs`](src/main.rs) | Entry point and composition root |

The layers depend inward, as Law 3 (`LAW-LAYERS`) requires:

```mermaid
flowchart TD
    Composition["composition root"] -.->|wires| Interfaces["interfaces"]
    Composition -.->|wires| Adapters["adapters"]
    Interfaces --> Application["application"]
    Adapters --> Application
    Application --> Domain["domain"]
    Interfaces --> Domain
    Adapters --> Domain
```

## Development

Run from the repository root:

```sh
cargo check
cargo test
cargo run -- --help
cargo run -- --version
```

The crate currently has no dependencies.

## Documentation

Documentation follows [the Markdown style guide](docs/markdown-style-guide.md). Check the Markdown with:

```sh
npx markdownlint-cli2@0.23.3
```

# Documentation

> Where to start reading Flatcode's documentation and which document owns each subject.

This hub is for readers, contributors and reviewers working on Flatcode. It maps the repository's documents by reader goal and links to the document that owns each subject rather than repeating it; where a guide or design document disagrees with [repository law](../AGENTS.md), the law wins. The repository is at the design and scaffold stage: the design documents describe intended mechanisms, and none of those mechanisms is implemented yet.

## At a glance

| Reader goal | Start with | Then read |
| --- | --- | --- |
| Understand the product | [Repository README](../README.md) | [Scope and M1](scope.md) |
| Change the repository | [Repository law](../AGENTS.md) | [Repository workflow](workflow.md) and the [frontier review checklist](../.github/REVIEW_CHECKLIST.md) |
| Understand a mechanism | [Design documents](design/README.md) | The design document that owns the mechanism |
| Write or review documentation | [Markdown style guide](markdown-style-guide.md) | [Repository workflow](workflow.md) |
| Write or review Rust | [Rust idioms and patterns review guide](rust-idioms-and-patterns-review.md) | [Repository law](../AGENTS.md), including Law 1 (`STYLE-IDIOMS`) and Law 6 (`STYLE-COMMENTS`) |
| Work with snippets | [Snippet registry](../registry/README.md) | [Snippet batches](../registry/batches/README.md) and the [snippet design](design/snippets.md) |

## Documents

| Document | What it establishes |
| --- | --- |
| [Scope and M1](scope.md) | Product scope, M1 scope, definition of done and scope control |
| [Repository workflow](workflow.md) | Issues, labels, pull requests, required checks, snippet batches and frontier review |
| [Markdown style guide](markdown-style-guide.md) | House style for READMEs and guides, with the documentation review checklist |
| [Rust idioms and patterns review guide](rust-idioms-and-patterns-review.md) | The Rust review checks behind Law 1 (`STYLE-IDIOMS`) |

## Sub-indices

| Index | Maps |
| --- | --- |
| [Design documents](design/README.md) | Intended mechanisms and the full list of design documents |
| [Domain](../src/domain/README.md) | The pure, language-neutral core and its subareas |
| [Application](../src/application/README.md) | Use cases, outbound port definitions and their subareas |
| [Adapters](../src/adapters/README.md) | Outbound implementations of application ports, grouped by target language |
| [Interfaces](../src/interfaces/README.md) | Inbound entry points, currently the command-line interface |
| [Snippet registry](../registry/README.md) | Snippet packages grouped by target language; no snippets are published yet |
| [Snippet batches](../registry/batches/README.md) | Batch manifests and the submission process |

## Related documents

- [AGENTS.md](../AGENTS.md) — repository law
- [Repository README](../README.md) — product overview and current status
- [Frontier review checklist](../.github/REVIEW_CHECKLIST.md) — what a frontier reviewer at Astra 6.3 or better checks before approval is recorded

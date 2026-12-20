![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Ask for a feature. Get a tested Rust file.**

A coding agent building a customer directory can ask for search instead of writing an index, ranking algorithm and pagination from scratch.

```sh
flatcode get "fast search" --out src/customers.rs
```

Flatcode checks the code and writes one ordinary Rust file. It includes the helpers and their tests, even when those helpers need other snippets. Your app has no Flatcode dependency.

The agent chooses what to index and names it in the language of the business.

```rust
pub mod customers;

use customers::RecordIndex as CustomerDirectory;
use std::num::NonZeroUsize;

fn main() {
    let mut directory = CustomerDirectory::default();
    directory.replace(42, "Ada Brooks", "Ada Brooks London");

    let (total, ids) = directory.page("London", 0, NonZeroUsize::MIN);
    assert_eq!(total, 1);
    assert_eq!(ids, [42]);
}
```

## What to tell your coding agent

> Replace FEATURE with the data structure and outputs you need, and NAME with a business name. Run `flatcode get "FEATURE" --out src/NAME.rs`. Only retry an ID that fits. Use the printed import, API and assumptions. Keep the file, tests and lints intact. Test each business rule through the public API. Run Cargo tests and Clippy. Search silently and summarize once.

For a path like `src/customers.rs`, Flatcode suggests a module declaration and an import for a sibling file. Use `pub mod` only for an intentional public API. If a private module leaves unused methods, report the conflict. Flatcode lists any required crates and leaves your manifest alone.

## What we are trying to achieve

| Goal | How Flatcode helps |
| --- | --- |
| Better code from smaller models | Reuse reviewed algorithms and focused tests. The agent concentrates on the business rules. |
| Fewer output tokens | Request a feature instead of generating its implementation and every helper. |
| Less duplicated validation | Keep checks, benchmarks and proofs with the code they cover. Applications still test how the parts work together. |

**[Proof of concept](docs/proof-of-concept.md)** · On tool hire search, Luna’s accepted Flatcode solution caught 12 of 12 injected faults against 10 for plain Rust. It cost about three times as much. Only one of four assisted runs met the acceptance checks.

## Development

The [Rust catalog](catalog/rust/README.md) is an unpublished MVP. With Rust 1.100.1 installed, run `cargo install --path . --locked --bin flatcode` from this repository. Try the example in a new Rust binary project, then run `cargo test`.

[Build plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp) · [Design](docs/design/README.md) · [License](LICENSE)

Copyright (C) 2026 Kevin Monaghan. All rights reserved. Flatcode is proprietary software. Third-party materials retain their own licenses.

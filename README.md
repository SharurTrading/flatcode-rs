![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

Can a small model write Rust that an experienced engineer would happily maintain? Flatcode supplies tested patterns. The agent names the concepts, writes the business rules and tests how they work together.

**[Final trial](docs/proof-of-concept.md)** · Luna caught one more kind of fault with Flatcode. Both Luna versions scored 7/10 in a blind maintenance review. Astra scored 10/10. The experiment fell short of the threshold for further development.

[Experimental Rust library](references/README.md) · [Study design](docs/design/evaluation.md#design-for-the-next-maintainer)

## Original CLI workflow

**Ask for a feature. Get a tested Rust file.**

A coding agent building a customer directory can ask for search instead of writing an index, ranking algorithm and pagination from scratch.

```sh
flatcode get "fast search" --out src/customers.rs
```

Flatcode checks the code and writes one ordinary Rust file. It includes the helpers and their tests, even when those helpers need other snippets. Your app has no Flatcode dependency.

The agent chooses what to index and names it in the language of the business.

```rust
mod customers;

use customers::RecordIndex as CustomerDirectory;
use std::num::NonZeroUsize;

fn main() {
    let mut directory = CustomerDirectory::default();
    directory.replace(42, "Ada Brooks", "Ada Brooks London");

    let (total, ids) = directory.page("London", 0, NonZeroUsize::MIN);
    assert_eq!(total, 1);
    assert_eq!(ids, [42]);

    assert_eq!(directory.remove(42), Some("Ada Brooks"));
}
```

## What to tell your coding agent

> Sketch the whole feature in a few lines of pseudocode using business names. Mark the rules the app owns. Then map reusable steps to engineering patterns, inputs and outputs. Group steps that one component can handle. Keep the sketch in your working notes.
>
> Run `flatcode get "FEATURE" --out src/NAME.rs` using a business name for NAME. Describe FEATURE in a few words, such as “schedule healthy tasks despite cycles”. Keep app types and business rules in the sketch. Check the API and assumptions before wiring it in. If a suggestion fits, replace FEATURE with the ID alone. Keep the exported file byte-for-byte intact. Put business rules in your own module. Preserve tests and lints. Test business rules through the public API. Run Cargo tests and Clippy. Search silently and summarize once.

Flatcode suggests a module declaration and a sibling import, lists any required crates and leaves your manifest alone. Use `pub mod` only for an intentional public API.

For example, a music storefront needs to respect regional licenses.

```text
when a release changes
    if the market has rights, index the album and track titles
    otherwise remove the release
when a listener searches
    convert the page number from one-based to zero-based
    return ranked release IDs and the total match count
```

The app owns licensing, field selection and page numbering. One inverted index handles updates, ranking and pagination.

```sh
flatcode get "inverted index with ranked search and pagination" --out src/releases.rs
```

Declare `mod releases;` in the parent. Record indexes include `replace`, `remove` and `page` by default. Add `--full` if you need record lookup or prefix completion.

## What we are trying to achieve

| Goal | How Flatcode helps |
| --- | --- |
| Better code from smaller models | Reuse reviewed algorithms and focused tests. The agent concentrates on the business rules. |
| Fewer output tokens | Request a feature instead of generating its implementation and every helper. |
| Less duplicated validation | Keep checks, benchmarks and proofs with the code they cover. Applications still test how the parts work together. |

## Development

The [Rust catalog](catalog/rust/README.md) is an unpublished MVP. With Rust 1.100.1 installed, run `cargo install --path . --locked --bin flatcode` from this repository. Try the example in a new Rust binary project, then run `cargo test`.

[Build plan](docs/scope.md) · [Repository checks](docs/workflow.md#direct-pushes-through-mvp) · [Design](docs/design/README.md) · [License](LICENSE)

Copyright (C) 2026 Kevin Monaghan. All rights reserved. Flatcode is proprietary software. Third-party materials retain their own licenses.

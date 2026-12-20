# Rust references

[Browse the snippet index](INDEX.md) for dependency graphs, record revisions and text search. Each file uses only the Rust standard library.

## What to tell a coding agent

> The read-only Rust reference library is in `../references`. Start with `../references/INDEX.md`. If a file fits, copy it unchanged into `src` under a business name and use it privately. Keep application rules in your own code. Work silently and summarize once.

## Check the library

Run from this directory with the pinned Rust toolchain installed.

```sh
cargo fmt --all --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
```

The tests cover the supplied code. Recheck each copy in its new project and test the application rules separately.

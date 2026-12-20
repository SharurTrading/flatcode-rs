# Rust references

Each linked file contains one reusable operation or data structure, its helpers and its tests. All use the standard library.

Find a match here or search `src/` with `rg`. Read the public API at the top of the file. Copy the whole file into your project under a business name. Declare it with a private `mod` in the parent. Keep the copy intact and put business rules in the caller. Use a local alias if the type needs a domain name. Test the caller, then run Cargo tests and Clippy in your project.

## Dependency graphs

- [Cycle plan](src/graphs/cycle_plan.rs) schedules the whole graph or reports missing inputs or cycles.
- [Partial plan](src/graphs/partial_plan.rs) schedules healthy tasks in waves and lists missing inputs and cycle members blocking each remaining task.
- [Rebuild plan](src/graphs/rebuild_plan.rs) schedules only changes and their dependents in a valid graph.
- [Critical path](src/graphs/critical_path.rs) computes earliest finish times from prerequisites and durations.

## Record revisions

- [Latest by key](src/revisions/latest_by_key.rs) keeps the first row on a tie for highest revision.
- [Latest consensus](src/revisions/latest_consensus.rs) separates disputed keys when the latest payloads disagree. Older conflicts have no effect.
- [Conflicting revisions](src/revisions/conflicting_revisions.rs) finds disagreements at any revision and returns row positions.
- [Revision as of](src/revisions/revision_as_of.rs) takes a snapshot at a cutoff. Later rows win ties.

## Text search

- [Ranked record index](src/search/record_index.rs) updates records and returns ranked ID pages for any matching word.
- [Faceted record index](src/search/faceted_record_index.rs) indexes words and tags. Match all words, filter by groups and return ID pages with counts, including zero counts for live tags.
- [Trigram index](src/search/trigram_index.rs) finds case-sensitive substrings in a borrowed text collection.
- [Term suggestions](src/search/suggest_terms.rs) ranks prefix completions by popularity.

## Check the library

Run from this directory with the pinned Rust toolchain installed.

```sh
cargo fmt --all --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
```

The tests cover the supplied code. Recheck each copy in its new project and test the application rules separately.

# Rust snippet index

Pick one row by behavior. Read the top of that file for signatures. Copy it unchanged under a business name. Each file includes its helpers and tests.

If you copy a file to `src/orders.rs`, declare `mod orders;` in the crate root. From a sibling use `crate::orders::Item`, where `Item` is the listed function or type. The old filename disappears.

Test one caller rule at a time through the public API. Choose inputs that expose a wrong answer.

- For each ordered list, give it at least two winners in scrambled order and assert that list separately.
- For combined filters, include a record that fails only the first condition and another that fails only the second.
- For empty results and boundaries, compare the whole response, including metadata.

## Dependency graphs

- [cycle_plan](src/graphs/cycle_plan.rs) — schedule the entire graph or return missing inputs or exact cycle members.
- [partial_plan](src/graphs/partial_plan.rs) — schedule healthy tasks in waves and report missing inputs and cycle members for each blocked task.
- [rebuild_plan](src/graphs/rebuild_plan.rs) — schedule changes and their dependents in a valid graph.
- [critical_path](src/graphs/critical_path.rs) — compute earliest finish times from durations and dependencies.

## Record revisions

- [latest_by_key](src/revisions/latest_by_key.rs) — greatest revision per key, first row wins ties.
- [latest_consensus](src/revisions/latest_consensus.rs) — greatest revision per key, separate disputed keys when winning payloads differ.
- [conflicting_revisions](src/revisions/conflicting_revisions.rs) — find conflicting payloads at any revision and return row positions.
- [revision_as_of](src/revisions/revision_as_of.rs) — snapshot at a cutoff, last row wins ties.

## Text search

- [RecordIndex](src/search/record_index.rs) — update records and page ranked IDs matching any word.
- [FacetedRecordIndex](src/search/faceted_record_index.rs) — update words and tags, match all words, filter by groups and page IDs with counts including zeros.
- [trigram_index](src/search/trigram_index.rs) — case-sensitive substring search on borrowed documents.
- [suggest_terms](src/search/suggest_terms.rs) — rank prefix completions by document frequency using `term_postings::TermPostings`.

# editing

Reserved module boundary. Not wired into the crate yet.

This area owns deterministic source changes: inserting, replacing, renaming,
binding names, managing imports, and applying AST transformations. Operations
update source together with whatever provenance and graph links the transaction
asks for.

It does not choose patterns, decide whether a change is permitted, or judge
whether the result is correct. Those are inputs from architecture, snippets,
and verification.

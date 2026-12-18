# snippets

Reserved module boundary. Not wired into the crate yet.

This area owns versioned snippet packages: manifests, parameters and their
schemas, declared guarantees and preconditions, implementations or composition
recipes, verification requirements, and provenance. It provides discovery and
selection over those packages.

It does not perform arbitrary source edits, run verification, or decide the
project's architecture. Those belong to the editing, verification, and
architecture areas.

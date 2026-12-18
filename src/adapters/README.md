# adapters

Reserved module boundary. Not wired into the crate yet.

This area isolates boundaries to external tools: Cargo for builds and tests,
rust-analyzer for semantic queries, Verus and related verifiers for proofs, and
Git for history and commits. Each adapter presents a narrow internal interface
and keeps tool-specific formats out of the core model.

Adapters report facts and evidence. They do not own architecture policy or
agent behaviour.

# verification

Reserved module boundary. Not wired into the crate yet.

This area owns invoking validators and recording their evidence: compilation,
lint, tests, bounded checks, symbolic proofs, concurrency checks, and
architecture checks where those are available. Results distinguish proven,
passed, failed, timed out, unsupported, and not run.

Code, contracts, and validators are inputs. Verification results are evidence
produced from them, not hand-authored status fields.

# transactions

Reserved module boundary. Not wired into the crate yet.

This area owns atomic changes that can span the architecture graph and source
code: plan, apply, validate, verify, and either commit or roll back. Commit
handling records the resulting state and the validation evidence that justified
it.

It does not contain the individual source edits, architecture rules, or
validators; it coordinates them.

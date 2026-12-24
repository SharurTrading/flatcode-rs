---
name: flatcode-author
description: Use when adding, reviewing or batch-testing reusable Rust snippets and compositions in Flatcode's development catalog. For an application that consumes Flatcode, use flatcode-architect to design it and flatcode-coder to write its rules.
---

# Flatcode Author

Read the checkout's [repository rules](../../../AGENTS.md), [Rust review guide](../../../docs/rust-idioms-and-patterns-review.md) and [batch plan](../../../catalog/rust/README.md#plan-the-next-batch). Confirm the tracking issue and scope before editing.

## Start with a failure

Name the caller, the engineering pattern and a bug the caller could ship. Check Rust's standard library and search the current catalog for the nearest implementation. Use the CLI built from this checkout.

For example, can a full queue return a job for retry? Inspect the exported operation and its tests.

```sh
flatcode get bounded_queue
```

If the behavior exists, reuse it. If only the interaction is untested, add a scenario. Compose existing modules when different callers repeat the same wiring.

## Build the smallest useful component

- Keep business decisions in the caller. Use readable Rust, explicit units and names that show who owns a value after failure.
- Follow the nearest leaf's [component layout](../../../catalog/rust/README.md#write-a-component). Keep the implementation and named behavior tests together. Register the import, assumptions, search terms and pinned dependencies in the adjacent `index.rs`. Check the folder index and test crate.
- For parallel batches, split ownership by folder and give one integrator the shared indexes. Keep independent acceptance cases separate.

## Check what ships

Match each guarantee to [evidence appropriate to the risk](../../../docs/design/snippets.md#how-much-validation-is-enough).

| Check | Use it for | Run |
| --- | --- | --- |
| Named tests beside the code | Every behaviour, boundary and failure | `cargo test --test components` |
| [Bolero property](../../../catalog/rust/README.md#check-properties-across-components) in `validation/` | Calculations and state changes over many inputs, compared with a simpler reference | `./check properties` |
| Kani | Every input within a small stated range | `./check kani` |
| Verus | An exact rule for all inputs | `python3 tools/check_proofs.py target/debug/flatcode-dev` |

Generate exact boundaries alongside random inputs. Break the component on purpose and confirm that a check notices. Reread a check after every repair, because it can pass by testing almost nothing. Report each proof’s scope. Exercise relevant shutdown and interleaving cases. Benchmark measurable performance claims. Name headless interaction tests after the exact module followed by the behavior. [Refresh the catalog snapshot](../../../docs/design/evaluation.md#catalog-snapshot) only after reviewing the complete run.

Export each candidate by ID with `flatcode get`. Try a short engineering term separately and check which component it returns. Pin the batch in a disposable blueprint's top-level `components`. Generate, test the wiring and regenerate to check local edits survive. Report what was reused, added or rejected and which checks ran. Keep [registry publication](../../../docs/design/snippets.md#registry-publication) separate.

When a change affects an agent's instructions, update the affected skill and its [CLI examples](../../../tests/cli.rs) together. Run `./check` before pushing and follow the [review workflow](../../../docs/workflow.md).

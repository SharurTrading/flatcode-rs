# Can small models choose their own components?

Luna and Terra each built Gallery twice, once with plain Rust and egui and once with the Flatcode CLI. We gave them the same brief and no shortlist. **Both found and used the right scheduling component. Three of four builds passed.** Only Terra reduced total feature code, by 2.1%.

| Hosted run | Implementation | Tests | Total source tokens | Independent checks |
| --- | ---: | ---: | ---: | --- |
| Luna | 3,698 | 1,282 | 4,980 | 17 passed |
| Luna + Flatcode | 3,240 | 1,864 | 5,104 | Type mismatch |
| Terra | 2,099 | 431 | 2,530 | 17 passed |
| Terra + Flatcode | 1,964 | 514 | 2,478 | 17 passed |

Luna wrote 12.4% less implementation code with Flatcode and added three more tests. All nine passed, but the app defined its own `PlanError`. The independent tests expected the host’s type and could not compile. Importing that type in a separate copy made all 17 checks pass. The original submission stays failed.

An Astra reviewer preferred plain Luna’s cached plan, descriptive names and actionable errors. Assisted Luna had the strongest responsive layout. The reviewer saw the imports but had no model labels or token counts.

## What the planner reused

Gallery schedules installation tasks in parallel rounds. The standard CLI guide mentioned `dependency_layers` in an example. Luna’s search ranked it first. Terra picked it from the alternatives. This tests selection and integration with the guide available.

Here’s part of plain Luna’s loop for finding the next round.

```rust
for task_index in ready {
    for dependent in &dependents[task_index] {
        remaining_prerequisites[*dependent] -= 1;
        if remaining_prerequisites[*dependent] == 0 {
            next_ready.push(*dependent);
        }
    }
}
```

Assisted Luna delegated every round to [dependency layers](../catalog/rust/data/graphs/planning/dependency_layers.rs) after validating the graph.

```rust
Ok(dependency_layers(&requirements).expect("validated prerequisites form an acyclic graph"))
```

The component reports every task blocked by a cycle. If two technicians wait for each other and a third waits for both, Gallery must flag only the first two. Both assisted apps still wrote that logic. Both assembled libraries replayed with six local tests each. This component has no formal proof.

## Where reuse stopped

Both agents wrote the editor themselves. The existing [collection editor](../catalog/rust/ui/egui/results/collection_editor.rs) moves items in the full list. Gallery swaps visible neighbors while keeping hidden works in place. These captures show the same filter and selection in a shared scrolling window.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

## What the experiment measured

An independent author wrote 15 hidden tests. Two additional checks covered 320 moves across five works and all 65,536 directed four-task graphs. Every build passed formatting, strict feature Clippy and its own tests, and ran at 500 and 1,050 points. Two separate click tests passed on all four after we adjusted the button lookup to recognize both “Remove” and “Request removal.”

We ran one pair per hosted model, `gpt-6-luna` at max and `gpt-6.1-terra` at medium, with up to six non-format builds each. Counts use `o200k_base` on final feature source. The shared host and types add 1,802 tokens per build. Generated libraries are excluded.

Luna made eight CLI calls and received 1,517 tokens. Terra made four and received 719. Counting source and manifest additions at build snapshots, CLI commands and responses at output-to-input prices of 5–10×, **the estimated cost rose 9.8–12.9% for Luna and 4.4–7.2% for Terra**. This estimate misses reasoning, file reads, other tools and edits between builds. Actual billing and [local inference](design/evaluation.md) remain unmeasured.

[Earlier Studio trial with preselected architectures](https://github.com/SharurTrading/flatcode-rs/blob/12dcbd905ecf3c4ee5404effed75568e7abe5c00/docs/proof-of-concept.md)

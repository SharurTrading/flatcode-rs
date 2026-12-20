# Would an engineer choose the Flatcode version?

**Recommendation for [#4](https://github.com/SharurTrading/flatcode-rs/issues/4) — stop investing in this approach.** Luna with Flatcode caught a fault plain Luna missed. It tied plain Luna in the blind maintenance review and fell three points behind Astra. The reader would merge Astra’s version and rework Flatcode’s handling of disputed tickets.

## One business change, three implementations

An orchard cooperative pays growers for deliveries. Two staff members can submit corrections for the same ticket. Only the latest revision counts, even when it moves the delivery to another depot. Disagreement at that revision blocks payment. Each affected depot needs to see the dispute.

A fresh Luna agent inherited each project without the original conversation. It had to introduce a five-crate minimum for processing fruit while leaving table fruit eligible from one crate.

| Result | Luna | Luna with Flatcode | Astra |
| --- | ---: | ---: | ---: |
| Independent tests before → after | 4/4 → 4/4 | 4/4 → 4/4 | 4/4 → 4/4 |
| Injected faults caught before → after | 5/6 → 7/8 | 6/6 → 8/8 | 6/6 → 8/8 |
| Initial source lines outside tests | 122 | 160 | 125 |
| Initial test lines | 250 | 504 | 188 |
| Blind review | 7/10 | 7/10 | 10/10 |

All six snapshots passed formatting, Clippy with warnings denied, project tests and independent tests. Source counts include supplied types, private helpers, comments and blank lines. We injected each fault separately into a disposable copy. The independent tests caught every injected fault. Plain Luna's tests missed reversed dispute IDs at both stages. That is one recurring gap.

The reviewer gave up to two points each for business names, rule visibility, separation, test clarity and ease of changing policy. Flatcode gained a point each on tests and policy changes, but lost one each on names and rule visibility compared with plain Luna.

## What made the difference

Flatcode's helper found the winning revision but returned only the ID for disputed tickets. Luna had to find the winning revision again to work out which depot should see the dispute. The application rebuilt a map for all tickets immediately after calling `latest_consensus`. This excerpt shows the duplicated decision.

```rust
revisions
    .entry(ticket.ticket_id.as_str())
    .and_modify(|revision: &mut u32| *revision = (*revision).max(ticket.revision))
    .or_insert(ticket.revision);
```

Astra kept depot membership alongside the dispute flag. For another row at the same winning revision, it updated both facts together.

```rust
self.disputed |= !self.ticket.agrees_with(ticket);
self.names_depot |= ticket.depot == depot;
```

Plain Luna also tracked those facts together, though it cloned the winning ticket. Astra borrowed it. The handoff was straightforward in all three projects. The maintainers of both the Flatcode and Astra solutions chose the same rule, leaving revision handling untouched.

```rust
let (minimum_crates, cents_per_crate) = match ticket.grade {
    Grade::Table => (1, 1_800),
    Grade::Processing => (5, 1_000),
};
```

## Decision rule and limits

Before running, we required both stages to pass, a localized change, no loss in fault detection and a result within one review point of Astra with at least as many fault catches. A substantial gain over plain Luna meant rescuing a failed stage, catching two additional distinct faults or gaining two review points. Tokens could not break a tie.

An independent Sol agent prepared the task, hidden change, acceptance cases and four initial faults plus one for the change. We added three probes before launch. The initial authors were GPT-6 Luna at maximum effort in two arms and GPT-6.3 Astra at high effort in the third. Each had one attempt with local repairs. Agents had separate working folders and instructions to stay inside them, without OS isolation. Only assisted Luna received a short [index](../references/INDEX.md) variant and added testing guidance. It copied a 132-line experimental version of the 270-line revision helper unchanged. We kept the experiment separate from the repository library. The [previous comparison](https://github.com/SharurTrading/flatcode-rs/blob/d2c3ea7d743c6ef7b44910d30126fa91c850f41c/docs/proof-of-concept.md) used the original library.

One Sol reader reviewed the complete trees and changes with labels hidden. Structure could reveal reuse. This is a model judgment on one task. We have no human sign-off, long-term maintenance data or per-agent billing for this run.

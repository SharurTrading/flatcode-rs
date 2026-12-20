# Can Flatcode help Luna deliver better Rust?

**The latest pilot missed the [quality and cost targets](design/evaluation.md#decide-what-to-change).** All six solutions passed the independent behavior tests. Only one assisted run used an unchanged component. Keep catalog expansion on hold.

| Result across three tasks | Plain Rust | Flatcode available |
| --- | ---: | ---: |
| Independent cases passed on first build | 39/39 | 39/39 |
| First builds passing all checks | 3/3 | 1/3 |
| Accepted final submissions | 3/3 | 2/3 |
| Faults caught by caller tests across all submissions | 18/18 | 17/18 |
| Input tokens (cached subset) | 684,088 (607,261) | 1,088,127 (994,194) |
| Output tokens | 33,891 | 47,053 |
| Estimated spend | $0.03070 | $0.04286 |
| Estimated cost per acceptance | $0.01023 | $0.02143 |

![Estimated cost per run. Only the receipt review used an unchanged export and matched the baseline cost.](../.github/assets/registry-pilot.svg)

## Where reuse helped

For receipt review, plain Luna maintained a map and updated it on each new revision. Its equal-revision check looked like this.

```rust
fn observe(&mut self, receipt: &Receipt) {
    if receipt.passed != self.passed || receipt.digest != self.digest {
        self.disputed = true;
    }
}
```

With Flatcode, Luna filtered by target and told a [local Rust function](../catalog/rust/data/records/resolution/latest_consensus.rs) which fields must agree. Runner names could differ.

```rust
let (latest, disputed) = latest_consensus(
    &matching,
    |receipt| receipt.component,
    |receipt| receipt.revision,
    |receipt| (receipt.passed, receipt.digest.as_str()),
);
```

Caller code fell from 55 to 27 lines at nearly identical cost. Both earned 8/8 for maintainability. The assisted tests missed reversed output order. Plain Luna caught it after adding a multi-record test.

## Where it broke down

- **Validation planning.** The full brief returned an unsuitable suggestion. Luna wrote its own planner and repaired a Clippy error. This counts as an accepted task with zero reuse. In a separate replay, `schedule healthy tasks despite cycles` retrieved the [complete planner](../catalog/rust/data/graphs/diagnostics/partial_plan.rs).
- **Catalog search.** Private integration worked automatically. Luna rewrote tag storage inside the export and fixed a separate Clippy error in its caller. We rejected the modified export. Restoring only the original file passed all 24 unit tests, 15 independent cases, six fault checks and strict Clippy. This replay earns no trial credit.

## How we judged it

We ran [hosted Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) at max effort once per condition per task against [this revision](https://github.com/SharurTrading/flatcode-rs/commit/29600f396a7e3d62b60ee3bb07f6823af457a575). Each had 15 minutes, offline tools, a fresh library and no access to the repository or hidden checks. Both arms wrote pseudocode first. Only assisted runs got Flatcode and request guidance. Afterward we clarified how to use a short request, retry with an ID alone and preserve the file.

We replayed each distinct build against formatting, strict Clippy, unit tests and hidden cases using fixtures derived from 545 catalog entries. Receipt outcomes were synthetic. The caller owned the business rules and had to preserve exported files. We injected six output faults per submission separately. One Sol reader saw randomized source without condition labels. It answered 15/15 questions per arm and scored naming, rule placement, separation and tests at 23/24 plain and 21/24 assisted. Code could reveal the condition.

[Run data](../.github/assets/registry-pilot.csv) includes failures and repairs. Caller lines exclude starter code, exports, tests, comments and blanks. Pilot estimates use $0.10/$0.01/$0.50 per million fresh input, cached input and output tokens. Output includes reasoning once. Setup, grading and local compute are excluded.

This is a small hosted comparison. It cannot isolate the effect of planning or predict local performance. [Earlier trials](https://github.com/SharurTrading/flatcode-rs/blob/f877c7b3683193feb3fdb42b266714cd9ab09bc3/docs/proof-of-concept.md) used different tasks and workflows.

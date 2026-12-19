# Can a smaller model write less code and still pass the same tests?

Luna and Terra built an audio export queue and a searchable field guide. **All four builds passed the same 15 independent checks.** With Flatcode, Luna wrote **39.2% fewer feature source tokens** and Terra wrote **43.4% fewer**.

| Hosted build | Exports | Field guide | Feature total | Including shared host |
| --- | ---: | ---: | ---: | ---: |
| Luna | 1,933 | 1,882 | 3,815 | 5,918 |
| Luna + Flatcode | 1,231 | 1,090 | **2,321** | 4,424 |
| Terra | 1,100 | 1,296 | 2,396 | 4,499 |
| Terra + Flatcode | 630 | 727 | **1,357** | 3,460 |

Assisted Luna wrote 3.1% less feature code than unassisted Terra. Including the identical host and data types, the within-model reductions were 25.2% for Luna and 23.1% for Terra.

| Terra with plain Rust and egui | Terra with Flatcode |
| --- | --- |
| ![Plain queue with inline status text](../.github/assets/mixes-plain.png) | ![Queue with distinct states, progress and cancellation](../.github/assets/mixes-flatcode.png) |

## What Terra wrote to cancel a waiting mix

### Plain Rust

```rust
pub fn cancel(&mut self, id: u64) -> Option<Mix> {
    let mut state = self.shared.0.lock().unwrap();
    let index = state.queue.iter().position(|mix| mix.id == id)?;
    let mix = state.queue.remove(index)?;
    state.rows.get_mut(&id).unwrap().1 = Stage::Cancelled;
    Some(mix)
}
```

### With Flatcode

```rust
pub fn cancel(&mut self, id: u64) -> Option<Mix> {
    self.board.cancel(&id)
}
```

The [job board](../catalog/rust/backend/scheduling/dispatch/job_board.rs) retains the outcome. The [monitor](../catalog/rust/ui/egui/feedback/job_monitor.rs) shows progress and lets users cancel queued work. The app decides which titles and track counts are valid. In the field guide, the app indexes names and habitats, keeps notes out of search and owns bookmarks.

## What the experiment checked

An independent author wrote the cases before coding. They check cancellation during a stalled render, recovery after failure, shutdown, Unicode ranking, stale index entries and bookmark lifetime. All builds also passed formatting, feature Clippy with warnings denied and their own tests. Two additional click tests exercised cancellation and bookmarking at 500 and 1,050 points on every build.

An Astra reviewer preferred assisted Luna’s caller code for its documented API, named limits and synchronized tests. The reviewer also found that plain Terra could leave an idle worker running if the caller skipped explicit shutdown. Library imports were visible during review.

We ran one pair per model with hosted `gpt-6-luna` at max and `gpt-6.1-terra` at medium. Each agent had six non-format build attempts. Assisted agents received a 267-token handoff for two preselected architectures. The library passed 54 separate local tests. The demo simulates rendering.

Counts use `o200k_base` on final feature source including tests, excluding libraries, prompts and reasoning. Counting additions at build snapshots including failed attempts gave reductions of 36.7% and 46.3% respectively. Billing, speed and [local inference](design/evaluation.md) remain unmeasured.

## Can agents still choose with less context?

Across [85 existing queries](https://github.com/SharurTrading/flatcode-rs/blob/fdc38088bada69d0374e20697e45112a03bf83dd/tests/fixtures/discovery.tsv), search output fell from 9,466 to 6,844 tokens. Both versions returned the expected module first 80 times and within the top three all 85 times. In a separate 12-task selection check, one fresh Luna agent per format chose all 12 intended components. Eight choices were below first place.

The separate macOS demo uses Terra’s assisted features with Flatcode window controls and styling.

![Native demo showing a completed mix, a failed mix, active progress and waiting mixes](../.github/assets/mixes-native.png)

[Previous Workshop comparison](https://github.com/SharurTrading/flatcode-rs/blob/fdc38088bada69d0374e20697e45112a03bf83dd/docs/proof-of-concept.md)

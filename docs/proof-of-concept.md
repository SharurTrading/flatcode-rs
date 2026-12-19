# Workshop · three desktop features built two ways

Luna and Terra each built a parts editor, a background job monitor and a searchable log viewer with and without Flatcode. **Luna used 41.9% fewer feature source tokens with Flatcode. Terra used 36.6% fewer.** All four builds passed 10 of 11 independent checks.

| Model and build | Inventory | Jobs | Logs | Feature total | Including host |
| --- | ---: | ---: | ---: | ---: | ---: |
| Luna | 2,065 | 1,527 | 1,597 | 5,189 | 7,883 |
| Luna + Flatcode | 1,217 | 1,098 | 698 | **3,013** | 5,707 |
| Terra | 1,266 | 983 | 904 | 3,153 | 5,847 |
| Terra + Flatcode | 972 | 632 | 396 | **2,000** | 4,694 |

Including the identical window host, types and persistence code, the reductions were **27.6% for Luna** and **19.7% for Terra**. Assisted Luna used 4.4% less feature code than unassisted Terra. One run per build gives us a reason to test again.

| Luna with plain Rust and egui | Luna with Flatcode |
| --- | --- |
| ![Plain Rust inventory with stacked edit fields](../.github/assets/workshop-rust.png) | ![Flatcode inventory with scrollable rows and a draft inspector](../.github/assets/workshop-flatcode.png) |

## What Luna wrote to remove a part

Deleting a part should select its successor, fall back to the previous part at the end and protect pending edits. Both versions keep the inventory rules in the app.

### Plain Rust

```rust
pub fn remove(&mut self) -> bool {
    if self.dirty() {
        return false;
    }
    let Some(id) = self.selected else {
        return false;
    };
    let Some(index) = self.parts.iter().position(|part| part.id == id) else {
        return false;
    };
    self.parts.remove(index);
    self.selected = self
        .parts
        .get(index)
        .or_else(|| {
            index
                .checked_sub(1)
                .and_then(|previous| self.parts.get(previous))
        })
        .map(|part| part.id);
    self.draft = None;
    self.confirm_remove = false;
    true
}
```

### With Flatcode

```rust
pub fn remove(&mut self) -> bool {
    self.editor.session.remove(&mut self.parts).is_some()
}
```

The [editor](../catalog/rust/ui/egui/results/collection_editor.rs) delegates those transitions to the [edit session](../catalog/rust/data/records/editing/edit_session.rs). Its tests include 6,561 sequences of four actions. The app supplies the fields and decides which names and quantities are valid.

## What the checks caught

All four passed formatting, strict feature Clippy, their own unit tests and independent scenarios covering draft safety, persistence, cancellation during a stalled job and ranked search over 10,000 entries. All missed the same rule. The brief said “trimmed” and the check required rejecting names with surrounding spaces. Some implementations trimmed them instead.

Code review caught a risk the eleven checks missed. Terra built its own controls around the lower-level session. In that assisted build, selecting another part before confirming removal could delete the wrong part. The reusable editor cancels confirmation if the selection or record changes.

In a separate follow-up we made rejection explicit and directed Terra to the complete editor. The new inventory module used 797 source tokens and the build passed 11/11. Both instructions changed, so we cannot attribute the result to either alone.

Visual review also caught a wide layout showing only two rows. We added a failing layout test, fixed the height and checked both themes. This later build is outside the comparison.

![Revised native inventory showing ten rows beside the inspector](../.github/assets/workshop-inventory.png)

## Measurement

We used hosted `gpt-6-luna` at max and `gpt-6.1-terra` at medium, with six non-format build attempts available to each agent. We preselected the library and froze the same eleven checks before coding. Its 59 local component tests are separate from the app results.

The table counts final Rust source including feature tests with `o200k_base`, excluding libraries, prompts and reasoning. Counting additions between build snapshots, including failed attempts, gave estimated feature reductions of 42.2% and 36.4% respectively. Billing, speed and [local model performance](design/evaluation.md) remain unmeasured.

[Previous Soundcheck trial](https://github.com/SharurTrading/flatcode-rs/blob/eb906bbd5444e5e5ba01f069dbc0243abe7b3ff6/docs/proof-of-concept.md)

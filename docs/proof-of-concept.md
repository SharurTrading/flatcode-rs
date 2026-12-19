# Soundcheck · a desktop app built two ways

Two teams built a radio rundown editor for the same 23-minute show. **The Flatcode build used 57% fewer source tokens for the window and save logic, and 7% fewer across the app.** The custom timeline and cue editor grew from 5,045 to 6,221 tokens, offsetting part of that saving.

| Plain Rust and egui | Rust and egui with Flatcode |
| --- | --- |
| [![Soundcheck in plain Rust showing the running order and cue editor](../.github/assets/soundcheck-rust.png)](../.github/assets/soundcheck-rust.png) | [![Soundcheck with Flatcode showing the running order and cue editor](../.github/assets/soundcheck-flatcode.png)](../.github/assets/soundcheck-flatcode.png) |

## Results

| Measure | Plain Rust | With Flatcode |
| --- | ---: | ---: |
| Independent app checks | 7/9 | **9/9** |
| Team-written tests | 6/6 | 6/6 |
| Strict Clippy | Passed | Failed on one nested `if` |
| Timing, editor and desktop source tokens | 9,953 | 9,158 |
| Final app source tokens | 11,359 | 10,564 |
| Of those, desktop shell and saving | 3,613 | 1,540 |
| Source tokens including observed edits | 13,309 | 11,029 |

**Both misses involved Save.** The plain Rust build missed the keyboard shortcut after Add cue and during a same-frame edit. A follow-up replay isolated the difference. Both saved with Command held. When Command was released in the same frame, only Flatcode saved. It reads the shortcut from the key event.

## Closing while a save is running

The app must wait for the submitted version and flag any later edits as unsaved. These are the two complete `Desk::finish` methods.

### Plain Rust

```rust
pub fn finish(mut self) -> State {
    if let Some(pending) = self.pending.take() {
        match pending.receiver.recv() {
            Ok(result) => {
                let _ = pending.worker.join();
                self.complete_save(
                    pending.submitted_revision,
                    pending.confirmed_revision,
                    result,
                );
            }
            Err(_) => {
                let _ = pending.worker.join();
                self.interrupted = true;
            }
        }
    }
    self.current_state()
}
```

### With Flatcode

```rust
pub fn finish(self) -> State {
    state_from_status(self.session.finish())
}
```

[SaveSession](../catalog/rust/storage/journal/files/save_session.rs) tracks the write and any later edits. [SaveWorkspace](../catalog/rust/ui/egui/workspace/save_workspace.rs) connects the editor to Save, keyboard shortcuts and status feedback. The team still wrote the timing rules, timeline and cue editor.

## After the trial

We moved Add cue and Save into the macOS title bar and fixed the nested `if`. This revised Flatcode build passed strict Clippy and all nine checks. It is excluded from the comparison above.

![Revised Soundcheck window with native controls, Add cue, appearance and Save in one row](../.github/assets/soundcheck-chrome.png)

## Trial scope

One hosted trial at [Flatcode 26f4026](https://github.com/SharurTrading/flatcode-rs/commit/26f402625288025c75f42ae5adf6c14ed53900fd). One Astra architect (`gpt-6.3-astra`, high) coordinated three fresh `gpt-6-luna` agents (max) per build. Both had two repair rounds. We withheld the same nine checks from both teams. The preselected Flatcode library passed 35 separate local tests across 18 modules.

We counted each Rust file with `o200k_base`. App totals include feature tests, shared types and the same native host. The edit estimate starts with each file’s first snapshot and adds new lines between builds, including failed attempts. Counts exclude libraries, prompts and reasoning. Billing and [local model performance](design/evaluation.md) remain unmeasured.

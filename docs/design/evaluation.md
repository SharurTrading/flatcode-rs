# Evaluation

> Can smaller models deliver higher-quality code within the same budget?

The [proof of concept](../proof-of-concept.md) reports completed trials. Score tool selection, discovery from descriptions and application correctness separately. Compare ID and descriptive requests against the same newly added components with a frozen model. Check which implementation was delivered even when a command succeeded.

The repeated [Rust pilot](../scope.md#rust-mvp) below remains a separate study.

Score correctness first. Save the caller at its first build and at the agreed cutoff. Run the same independent checks on both. Report first-pass behavior, first-pass success including lint and caller tests, repairs and final acceptance separately. A failed solution still costs tokens. Include failed attempts and repairs in the cost per accepted task. If none pass, report the spend and zero acceptances.

Count discovery, assembly, actual imports and accepted work separately. A model can find a worker and still handwrite the entire queue. Label source-token estimates separately from measured usage.

Use the agent’s final usage counters for each run. Report input, its cached portion and total output separately. Count reasoning once when it is already in output. Price each request at the model’s applicable API rates for uncached input, cached input, writes and output. Link the rate card and distinguish estimates from invoices. When usage is unavailable, mark it unknown. Source length measures code written.

For desktop work, inspect the running application at wide and compact sizes. Check contrast, clipping, missing glyphs, focus, selection and error recovery. Drive a real action while work is stalled. A passing widget test alone cannot establish usability.

## What the first trials showed

From these trials we kept the methods and the lessons, then removed the apps and raw data. The [full record](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md) and its data stay in Git history at that commit.

| Lesson | Evidence |
| --- | --- |
| An architect should hand out one section at a time | From one blueprint, the [harbour app](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#harbour-in-sections) built all at once passed 39 of 41 hidden checks and saved a vessel under its owner’s ID. Built in sections it passed 41. |
| The architect should write the tests | In the [hire shop](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#hire-shop-trial), Muse’s code had no wrong behaviour in the first build, but 77 of its expected replies were flagged. |
| Every rule needs a refusal and an exact limit | Both [grants apps](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#grants-trial) missed the same four faults. No example showed those requests being refused. |
| Property tests find what examples miss | The hire shop’s scenarios missed eight faults that depend on combinations of commands. Its property test caught seven. |
| Someone must read the tests | While repairing a [property check](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#muse-on-flatcodes-own-code), Muse weakened it until it tested almost nothing. It still passed. |
| Smaller models are not ready for this | [Ministral 14B](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#command-guard-replay) could not build a freight app unaided. |

These are single runs, several without a comparison, and we changed Flatcode during some of them.

### Box office cost trial

Does Flatcode with a free local coder cost less than Claude Opus working alone? **Not here. It cost 74% more, for the same measured quality.**

The app is a theatre box office with 21 write commands. It covers bookings, memberships, vouchers, refunds and payouts. Both sides used Opus 5.6 at high effort, with the same brief, file tools and quality bar. Opus alone never heard of Flatcode or Muse. With Flatcode, Muse wrote the function bodies and Opus did the rest. Each change went to a new session. We fixed the brief, hidden checks, 18 faults and both changes first, and Flatcode did not change during the trial.

| Stage | Opus alone | Opus, Flatcode and Muse |
| --- | ---: | ---: |
| First build | **$1.62**, 14 min | $2.51, 12 min |
| Add a command | **$1.00**, 3 min | $1.71, 6 min |
| Change three rules | **$0.71**, 1 min | $1.56, 6 min |
| **Total** | **$3.33**, 18 min | $5.78, 24 min |
| Hidden checks after each stage | 59/59, 64/64, 68/68 | 59/59, 64/64, 68/68 |
| Planted faults caught, first build and final app | 14/14, 16/16 | 14/14, 16/16 |
| Tests at the end | 84 | 120 |

| Opus tokens, all stages | Opus alone | Opus, Flatcode and Muse |
| --- | ---: | ---: |
| Uncached input | 44, under $0.01 | 98, under $0.01 |
| Cache writes | 215,265, $1.72 | 381,439, $3.05 |
| Cached input | 1,047,226, $0.21 | 4,151,883, $0.83 |
| Output | 69,745, $1.39 | 94,698, $1.89 |

- **Muse saved little.** It wrote 10,646 tokens in 12 assignments, worth $0.21 at Opus prices. Application code is a small part of the bill. Thinking, tests, checks and reading cost far more, and the architect still pays for those.
- **Flatcode added reading and writing.** Opus read the guides, a 59 KB blueprint and the tool’s output, then wrote the design, the assignments and longer tests.
- **Muse did its part.** All 12 assignments were accepted, and Opus only tidied them.
- **Both apps read well.** Opus alone gave every refusal a name. Flatcode’s commands can only answer “refused”, and they cannot list a table’s rows, so finding the next show needed an extra index table.

Costs use the [published prices](https://platform.claude.com/docs/en/about-claude/pricing) per million tokens: $4 uncached input, $8 one-hour cache write, $0.20 cached input and $20 output. They match the session’s own totals. A subscription is not billed this way. With five-minute cache writes at $5, the gap would be similar.

This is one app that fits easily in Opus’s context, with one run of each. It says nothing about larger projects or a cheaper architect. We wrote the brief, the checks, the faults and Flatcode, and read the code ourselves. The [raw results](../../results/box-office.csv) have every count.

### Courier relay trial

The app is a `tokio` library with 16 rules covering retries, timeouts, order for each customer, crashes in the sender and shutdown. We fixed the brief, 39 hidden checks and 15 faults before either build began. Our own reference passed every check, and the checks noticed every fault. The [raw results](../../results/relay.csv) list each check and fault.

| | Claude architect, Muse coder, Flatcode | Muse alone |
| --- | ---: | ---: |
| Hidden checks | 39/39 | 37/39 |
| Planted faults caught by the app’s own tests | 15/15 | 9/15 |
| Tests | 61 | 14 |
| Muse calls | 13 | 7 of 16 allowed |
| Public code in the requested module | Yes | No, scored through an adapter |

- **With Claude**, two of Muse’s four first drafts were fine. One did not compile because Muse guessed how `tokio` behaves, and one worked but was too tangled. Claude wrote the blueprint and tests but no application code.
- **Alone**, Muse stopped once its tests passed. A retry that was due while every worker was busy made it spin forever. A very long wait overflowed the clock and crashed. Its tests did not notice messages overtaking a retry, or sends that kept running after an abort. Its review of its own code found none of this.
- **Muse as architect** had a blueprint and one test file after 19 turns and about 75 minutes, so we cancelled it. Faults in our runner cost several restarts, and other work slowed the computer. It shows nothing about whether Muse can do the job.

This is one run of each. Claude designed, tested and reviewed the first build, so the gap measures the whole team and not Flatcode alone. There was no later change. We replaced the scoring script partway through, because a crash made it lose count, and scored both builds with the new one.

The trial also found problems in Flatcode, fixed afterwards. A library needed a component it did not use and an empty `main.rs`, could not ask for `tokio` directly and could not be verified by its own tests.

### What the coder logs show

We read the saved Muse logs from the grants, harbour and hire shop trials.

| Pattern | Evidence | What it means |
| --- | --- | --- |
| **One confusing name caused most early failures** | In the first harbour run, 8 of 19 functions did not compile first time. Seven gave an ID and its row the same name. After arguments became `berth_id`, 10 of 69 functions in four later runs needed a repair, only two of them for compiler errors. | Fix the assignment before blaming the model. |
| **References are mostly untested** | Generated functions get copies of rows, so they rarely borrow anything. When Muse wrote the whole grants and harbour apps, its compiler errors included mixing up values and references, borrowing twice and borrowing from a value that was already gone. | Measure this before giving Muse such code. |
| **Tests took most of the coders’ time** | In the hire shop, 70% of coder time went on tests, and 77 expected replies were flagged as wrong. | The architect writes the tests. |
| **Some checks could never fail** | The hire shop architect found needless checks in most sections. The behavior was correct. | The coder guide now forbids them. Review still has to look. |

These trials used one model and generated functions without `async`, so we tested harder Rust separately. The later harbour builds also had other improvements, so the new names may not explain the whole drop.

### What Muse can write

We removed the function bodies from 30 catalog components, six for each pattern, and asked Muse to write them again. It saw the documentation, types and signatures, but not the tests. After a failure it saw the error and could repair the code twice. We fixed the selection and scoring first. The [raw results](../../results/rust-patterns.csv) list every component.

| Pattern | Passed first time | Passed after one repair | Passed strict lint first time |
| --- | ---: | ---: | ---: |
| Borrowing and lifetimes | 6/6 | 6/6 | 6/6 |
| `async` | 5/6 | 6/6 | 4/6 |
| Traits | 4/6 | 6/6 | 5/6 |
| Threads | 4/6 | 6/6 | 1/6 |
| Plain logic | 4/6 | 6/6 | 1/6 |

The 12 thread and `async` answers also passed at least 200 repeated runs each. **Passing was not enough.** Reading the code found problems the tests missed.

- A worker kept accepting requests while it was aborting, although its documentation says it stops. A new test confirmed it, and our own version passes that test.
- Three answers filled a case that cannot happen with an endless loop or a busy wait.
- When lint refused one clock, Muse switched a timeout to the system clock, which can jump.
- One answer rewrote a component it had been given.

We tightened the instructions and repeated six components. All six passed, and most of these problems went away. Two workarounds remained. One answer replaced the endless loop with `expect`, then with `abort` when lint refused that. Our function signature had left it no better choice, so we changed the signature. Another passed lint by adding `allow` attributes.

**Instructions move a workaround. A rule and a better signature remove it.** Generated apps now [refuse this code](architecture-model.md#wire-commands-to-handlers). The same check found six `expect` calls in four catalog components, which our lint had skipped because Clippy treats everything built from `tests/` as test code. We removed them.

This was one model and one run on components of 25 to 110 lines. Muse filled in a design it was given, so this does not show that it can design traits, lifetimes or concurrency itself. We knew the first answers when we chose the six to repeat.

### Record a new trial

1. Fix the brief, hidden checks, planted faults and later change before anyone starts. Leave Flatcode alone until scoring ends.
2. Report hidden checks, faults caught by the app’s own tests, repairs, who wrote what and how long the rules are. Say what the run cannot show.
3. Save raw rows as `results/<trial>.csv` and link them from here. Keep the app outside the repository.

## Catalog property checks

The [validation workspace](../../validation/lib.rs) imports 133 catalog modules, including dependencies. On Apple Silicon, `./check properties` passed 406 tests. These comprise 351 inherited tests, 50 Bolero 0.13.7 properties and five focused integration tests. The properties use 1,024 to 4,096 iterations per run. Sampling cannot establish universal correctness.

All 14 non-UI components marked as architectures were exercised directly or through another component. [Scheduling](../../validation/planning.rs) checks six-task graphs against path enumeration and two resource pools against a tick-by-tick ledger. [Search](../../validation/discovery.rs) checks that edits, removals and rejected replacements leave the right ranked results and tag counts. [Delivery](../../validation/delivery.rs) covers journal replay, queued cancellation, draining invoices and obsolete search results. The four delivery scenarios also passed ten repeated runs. They do not cover all thread interleavings or power failures.

Kani 0.69.0 with CBMC 6.11.0 verified all 13 [symbolic properties](../../validation/symbolic.rs) with a reachable input for each. One checks that stale completions and cancellations cannot claim a newer search result. The window check uses full-width unsigned timestamps and durations. Other checks narrow the domain. The audio check fixes stereo 24-bit frames and varies the byte count over `u16`. We stopped a separate full `i64` timestamp proof after five minutes without a verdict. The completed symbolic check covers signed 16-bit seconds around the epoch. Bolero also samples full-width seconds.

In the initial pilot we changed one implementation at a time in disposable copies and ran only the relevant new property. The first run detected seven of nine changes. It missed an exclusive start time and rounding every half down. Kani caught the time error. After generating exact starts and half units, the repeat detected all nine. The other changes broke negative seconds, ranking order, FIFO order, search deletion, record size limits, audio sign extension and row boundaries. This is a regression check on known faults, with no estimate of defect rates in new code.

In a separate architecture trial, all ten faulty copies compiled and the targeted new scenario failed on each. We restored the original source between faults. An earlier edit that failed compilation was discarded and replaced with a compiling change.

| Interaction | Planted faults detected |
| --- | --- |
| Rebuilds and bookings | Rebuilt unaffected tasks. Discarded the first pool’s blocked times. |
| Search | Kept old tags after replacement. Reversed exclusions. Reversed suggestion popularity. Left a deleted document in the index. |
| Storage and workers | Accepted a stale write. Ignored cancellation. Dropped admitted requests on drain. Displayed an old search result as current. |

## Catalog snapshot

The Rust component suite passed 4,087 tests on Apple Silicon. That includes 28 headless interactions across the 26 egui architectures. The [editors](../../tests/scenarios/ui_editors.rs) cover draft identity and conflict resolution, the [shells](../../tests/scenarios/ui_shells.rs) cover responsive navigation and action gating, and the [workflows](../../tests/scenarios/ui_workflows.rs) cover persistence, cancellation and selection. These tests drive egui frames without a native window. They cannot judge the look of the app or platform integration.

Search results and assignment shortlists carry an `evidence` summary. The coder sees it in pattern descriptions, component handoffs and exports. A property suite participant can be a dependency. A bounded Kani scenario concerns only its stated inputs and a Verus result concerns only the declared specification. No result transfers to a consuming project, changes ranking or skips checks.

To refresh, run `python3 tools/check_catalog_snapshot.py` from the repository root with Kani and the pinned Verus on PATH. It runs the component, property, Kani and Verus suites including negative controls, then prints a fingerprint if the inputs still match. Review the test coverage and tool versions before recording the fingerprint in [snapshot.sha256](../../validation/snapshot.sha256). Rebuild the CLI. The snapshot is historical. A changed catalog, scenario, validation source, pinned dependency or tracked checker makes it stale across the catalog on rebuild. The receipt records no execution on the consumer’s machine.

## Blueprint rate checks

We replayed [water credits](../../examples/blueprints/credits.toml) against the earlier per-unit calculation (362/362 matches). A second generated app used shipment tracking, sequence numbers and accounts. Its first three boxes cost 100 each and the next five cost 25 each, with no bonus. The reference matched a separate price-list calculation on 1,000 randomized inputs (seed 8027). Two scenarios per app went through review, Rust formatting, Clippy and test execution. After comparing the calculations in Python, we also ran all 1,362 cases against Rust using the separate calculations for expected values. All passed. We adapted the previous water handler to call the new Rust band helper and wrote the freight handler by hand. No model benchmark ran in this replay.

Rendering 100, 1,000 and 10,000 distinct two-reading scenarios took 0.9, 9.4 and 98.8 ms respectively (median of five runs, including JSON parsing and repeated reference evaluation). Output reached 2.45 MB. These figures exclude compilation, review and fault selection. Fault selection still runs Cargo per mutation. Keep a small set of tests that catch different mistakes.

Run `python3 tools/check_proofs.py target/debug/flatcode-dev` with the pinned Verus release after building both binaries. All 16 isolated functions verified their stated postconditions and each rejected a deliberately faulty version. The generated blueprint carried the same 16 verification units byte for byte. For the band calculation we replaced the upper clip with a maximum. The proof checks the Rust source against its arithmetic specification. It says nothing about the Python reference, the chosen prices or the app’s use of that source.

Read each guarantee with `flatcode-dev catalog --proof --json`. Interpolation and rescaling prove exact results on success and reject invalid inputs. They leave open whether every valid call succeeds. The PCM check establishes the successful quotient and rejects frame-width overflow. Tests still cover partial frames.

## Local settings for handler work

Seventeen setups wrote the same four commands of a trial app on the 32 GB M2 Max, one pass each. The table shows nine. Each prompt is about 2,550 tokens and shares its first 1,800 with the others. Reply lengths differ, so compare the writing rate as well as the total.

| Setup | Lanes | Seconds | Tokens/s while writing |
| --- | ---: | ---: | ---: |
| MLX 3-bit | 1 | 96.5 | 22.5 |
| MLX 3-bit, shared brief as the system message | 1 | 68.8 | 21.8 |
| MLX 3-bit, shared brief as the system message | 2 | 84.2 | |
| GGUF with helper, 64k context | 1 | 105.6 | 32.8 |
| GGUF with helper, tuned | 1 | **53.8** | **39.5** |
| GGUF with helper, tuned | 2 | **51.2** | |
| GGUF with helper, tuned, 128k context | 2 | 146.8 | |
| GGUF with helper, tuned | 4 | **41.2** | |
| GGUF with helper, 256k compressed context | 4 | 75.6 | |

**Reading cost more than writing.** In the first MLX run, 75 of 96 seconds went on rereading the brief. `--swa-full` keeps the whole sliding window, so later calls reuse any shared opening without changing the prompt. Tuning also raised the prefill batch to 2,048 and left the cache uncompressed. Guessing 7 tokens beat 4 and 15.

**The helper needs a matching model.** In MLX it had about two tokens accepted per block. It slowed the 3-bit build to 19.3 tokens/s, and raised the 4-bit build from 17.9 to 23.7 in a shorter two-command run with a 26.6 GB peak. The GGUF helper had about four or five accepted.

**Memory limits lanes.** The tuned GGUF needs 17.6 GB of model files plus 5 GB. Two or four lanes sharing 64k use about the same memory. Two save only 5%, but four save 23%. At 128k the extra memory reaches 13 GB and the Mac swaps. MLX 3-bit is the smallest at 14 GB.

We put the commands from eight of these setups into the app. All 237 tests passed each time. ### A context for each coder

The fastest setup shares 64k between all coders. We gave each one its own context instead, and ran the same four commands together once per setup. Memory excludes 17.6 GB of model files.

| Context per coder | Stored as | Memory | First turn, seconds | Second turn, seconds |
| --- | --- | ---: | ---: | ---: |
| 64k shared by four | 16-bit | 4.9 GB | **45** | 7.0 |
| 128k | 16-bit | 8.7 GB, swapped | 101 | |
| 128k | 8-bit | 4.4 GB | 79 | 6.7 |
| **150k** | 8-bit | **5.0 GB** | 78 | 7.2 |
| 256k | 8-bit | 10.0 GB, swapped | 143 | 14.6 |
| 256k | 4-bit | 4.6 GB | 78 | 7.3 |

Our [setup for Muse](../../README.md#use-a-free-local-coder) is now 150k each in 8-bit, with two coders at once by default to leave memory for tests. We passed over 4-bit because heavier compression risks accuracy in long contexts, which these short commands do not test. The first turn is slower because coders no longer reuse one reading of the same brief. Muse reads about 160 tokens a second, so filling 150k would take over 15 minutes. The largest of our 75 logged assignments used 15,317 tokens.

## Compare against a Rust starter

Before the [full pilot](#first-measurable-slice), run a small diagnostic under [#4](https://github.com/SharurTrading/flatcode-rs/issues/4). Use stock E4B for three matched changes in six isolated sessions. Both versions start working and use the same Rust components, record types, public behavior and independent checks. One has handwritten integration and the other uses the blueprint. Include the work to prepare each version.

Start each pair from clean baselines. Add a second consumer of one eligibility rule, change a threshold without losing dependency handling, then change a rounding rule at the limits of integer arithmetic. Alternate order. Give the same brief and at most two rounds of compiler or public-test feedback. Keep hidden checks separate. Inject one relevant fault per change. Ask a blind reader to find the rule, callers, error behavior and regression test. Verify regeneration preserves local edits.

Require at least two accepted assisted changes, no loss in first-pass or final acceptance, fault detection or reader accuracy, and a gain in accepted changes, repairs or total human effort. A false acceptance blocks expansion. A tie favors the starter. If the compiler wins, repeat with stock Muse on fresh changes before drawing wider conclusions. Keep training, catalog growth and new navigation commands on hold during this comparison.

## First measurable slice

Use **two local coding models, two tasks and three paired trials** per model and task. Each pair runs once with Flatcode and once without it. That gives 24 runs. Use the models available on the test machine and record the exact builds before starting.

| Task | What to change | What independent acceptance must catch |
| --- | --- | --- |
| Job list | Bind a function that counts complete pages of jobs. | Wrong rounding, zero page size, a misleading name and stale results after rebinding. |
| Job runner | Change the scheduling rule in a working runner. Keep the actual change out of worked examples. | Early starts, the wrong result at the exact boundary, missed eligible work, broken cancellation or shutdown. |

The page task tests a worked example. The scheduling change tests transfer to a new request. Report them separately. Give both arms the same task inputs. Keep held-out cases and reference answers private until scoring.

### Run each pair

1. An independent author fixes the requirements, acceptance cases, initial project snapshot, allowed tools, model settings, time and repair budgets. Freeze the scoring method before looking at outputs.
2. Start each arm in a clean workspace. Use the same model build, quantization, task, seed, hardware, API, underlying tool access and budgets. Alternate which arm goes first. Keep prompts, evidence and conversation history separate.
3. Give both arms the same business facts. In the assisted arm, let the harness supply the scaffold, proposed bindings, contracts, protected checks and open slot. Record the extra context and setup cost. Label a manual rehearsal separately.
4. Apply the same independent acceptance to the resulting behavior. Check architecture, idioms, documentation, applicable budgets and evidence. For the assisted arm, verify the engine also rejects stale or weakened checks. Save unsuccessful attempts, diagnostics and all repairs.
5. Have a reader who does not know the condition explain the API, units and failure behavior, then locate the rule and its failure test. Score each answer against the same expected facts. Record mistakes and time.

### Decide what to change

Report results by model, task and condition. Keep failed attempts in the totals.

| Measure | Calculation |
| --- | --- |
| Verified completion | Independently accepted runs out of three. A build alone earns no credit. |
| Output tokens | All output tokens, including failures and repairs, divided by accepted runs. With zero successes report the raw count and leave the ratio undefined. |
| Readability | Correct reader answers out of the same questions, plus time to find the rule and test. |
| Effort | Input tokens including scaffold context, elapsed time, machine cost, provider charges and human minutes. Separate setup from repeat runs. |
| Coverage | Cases passed and cases solved entirely by composition, each over the fixed case list. Record novel code separately. |

Set the budget and quality measures before running. For each model, require at least one assisted success per task and preserve accepted counts, first-pass success, reader accuracy and detection of injected faults. Look for a measurable improvement in at least one of those outcomes, fewer repairs or a stronger independent review of naming, rule placement, separation of concerns and tests. Fewer lines or tokens alone do not establish quality.

Compare the initial build and a sequence of changes to the same project. Charge discovery, architect selection and all repairs. Report maintenance separately and divide total cost by accepted deliveries. For the pilot, allow up to 10% above plain Rust. With no baseline successes, report the raw outcomes and repeat before comparing costs. Expand only when each model clears both the quality and cost criteria.

For local runs, record hardware, elapsed time, resource use and human intervention. Track energy and hardware costs when measurable. A zero API bill leaves these costs open. Keep hosted estimates separate.

- Wrong business behavior with passing component tests calls for a better contract or an independent acceptance case.
- A reader who cannot locate the rule points to a naming, ownership or documentation problem.
- A model repeatedly editing the scaffold points to a missing slot or a misplaced boundary.
- More context or repairs than the work saves calls for a smaller brief or a simpler operation.

Track follow-ups as issues linked to the [pilot](https://github.com/SharurTrading/flatcode-rs/issues/4). Make one change to the design and repeat the affected comparison on fresh cases.

## Testing catalog search

Keep a small set of real requests with independently judged acceptable answers. Include an exact ID, unfamiliar wording, an ambiguous search, an incompatible near match, a missing capability and a service description requiring several components. Hold out some requests and newer package versions from training.

Compare the same tasks against text and filters, a generic model using the API and, later, a small local specialist. Measure how often a usable result appears in the first three, coverage of required components, invalid suggestions, correct clarifications and accurate reports of missing parts. Record tool calls, tokens and median and p95 latency on the target machine. Check the assembled result too. A plausible list can still contain incompatible parts.

### Use Flatcode on itself

Once the engine supports a real change, try extending its catalog in two isolated worktrees from the same commit. Give the same model and budget to each, one with Flatcode and one without. Keep tests, catalog revision and scoring fixed. Review both changes independently before adopting either, then revalidate any selected changes together. Keep the job runner as an external comparison. Score improvements on fresh tasks separately from the 24 pilot runs.

## What the pilot cannot establish

A claim of frontier quality needs a larger conventional model under the same acceptance conditions. Broader claims need unseen registry revisions and held-out composition, maintenance, upgrade, refactoring and bug-fix tasks. Report noise, task selection, leakage risks and environment differences.

Measure evidence reuse separately. Compare accepted registry evidence with imported reruns. Count the cost of producing evidence, duplication avoided by the consumer, deliberate imports and remaining project checks. Investigate a specialist, parallel work or automatic performance selection only against a measured problem.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Task rights | Start with original private fixtures. Public tasks require recorded source, revision, attribution and permission to redistribute inputs, fixtures and results. |
| Q2 · Cost | Separate setup from each run. Report input and output tokens including retries, machine time, provider charges and human minutes. Publish rates for any cost conversion. |
| Q3 · Sample size | No predictive minimum is established. Use the pilot for feasibility. Broader claims require held-out tasks across the categories above and unseen registry revisions. |
| Q4 · Inherited evidence | Count each distinct accepted registry obligation once. Report production cost, avoided work, deliberate reruns and later-stage effort separately. |
| Q5 · Hardware | Compare policies within one hardware and workload profile. Repeat on other targets to detect ranking changes. Limit conclusions to measured environments. |

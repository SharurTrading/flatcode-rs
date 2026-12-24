# Evaluation

> Can smaller models deliver higher-quality code within the same budget?

The [proof of concept](../proof-of-concept.md) reports completed trials. Score tool selection, discovery from descriptions and application correctness separately. Compare ID and descriptive requests against the same newly added components with a frozen model. Check which implementation was delivered even when a command succeeded.

The repeated [Rust pilot](../scope.md#rust-mvp) below remains a separate study. [Performance](performance.md) covers runtime budgets for the generated software.

Score correctness first. Save the caller at its first build and at the agreed cutoff. Run the same independent checks on both. Report first-pass behavior, first-pass success including lint and caller tests, repairs and final acceptance separately. A failed solution still costs tokens. Include failed attempts and repairs in the cost per accepted task. If none pass, report the spend and zero acceptances.

Count discovery, assembly, actual imports and accepted work separately. A model can find a worker and still handwrite the entire queue. Label source-token estimates separately from measured usage.

Use the agent’s final usage counters for each run. Report input, its cached portion and total output separately. Count reasoning once when it is already in output. Price each request at the model’s applicable API rates for uncached input, cached input, writes and output. Link the rate card and distinguish estimates from invoices. When usage is unavailable, mark it unknown. Source length measures code written.

For desktop work, inspect the running application at wide and compact sizes. Check contrast, clipping, missing glyphs, focus, selection and error recovery. Drive a real action while work is stalled. A passing widget test alone cannot establish usability.

## Hire shop trial

A fresh Claude Opus architect and local Muse built an equipment hire shop from its brief. The app has 23 write commands and seven queries for bookings, bonds, late fees, debts, repairs and spare parts. The later request adds a `SWAP` command and caps the late fee.

We fixed the brief, change request, 123 scoring histories and 13 fault descriptions before the architect started. Flatcode stayed at one version throughout. The architect was told not to look for hidden checks, saw no scores and received the change after the first build was scored.

| Release | Hidden histories | Named tests | Planted faults caught | Muse jobs | Muse time |
| --- | ---: | ---: | ---: | ---: | ---: |
| First build | 59/59 | 143 | 11/12 | 12 | 75 min |
| Change | 64/64 | 170 | 12/13 | 2 | 5 min |

Strict Clippy and formatting passed on both releases. The architect edited no application code. The finished business rules are 506 lines in seven files, the longest 163. We read all of them and found nothing wrong. The [job log](../../results/hire.csv) and [faults](../../results/hire-faults.csv) list each row.

**The two stages divided the work differently.** In the first build, Muse wrote the code and, in fresh contexts, the tests. During that build the maintainer proposed that the architect should own the tests. We recorded that before scoring anything and used it for the change.

**Muse’s code was better than its tests.** In the first build the architect found no wrong behaviour in the code. Its own calculation of the rules flagged 77 expected replies in Muse’s tests, mostly sums that left out a bond or a second hire. It gave Muse the corrected figures, so those tests are partly the architect’s work. In the change, Muse’s `SWAP` saved the old item under the number of its kind. Eight scenarios and the property test failed, and one repair fixed it.

**The architect’s tests had gaps too.** One scenario was refused for the wrong reason, and its first correction missed a sum that wraps round. Breaking the code on purpose, one line at a time, exposed both.

**Both releases missed the same planted fault.** No test tries to retire a reserved item. The tests try most other states, and the property test never sends `RETIRE`.

**What the property test adds.** After each of 30,000 random requests it checks that money, items and parts still add up. The architect wrote 12 faults that depend on combinations of commands. The scenarios missed eight, and the property test caught seven of those. It was not needed for any of the 13 planted faults. The architect wanted Bolero, but Flatcode blocked extra test dependencies, so the test has its own small random generator.

**Fixed after scoring.** The trial exposed five problems in Flatcode.

- Invalid text stopped a generated app. It now gets `ERR`.
- Shared functions could not name the app’s records in the short form.
- `--help` failed on most commands.
- Generated apps could not use a test library. An architect can now choose Bolero.
- `flatcode merge` could not remove an entry.

The finished hire shop, regenerated with these fixes, still passes its 170 tests. The scores above come from the version before them.

**Limits.** This is one run with no comparison, and the change is a smaller task than the first build. The architect is a frontier model that did much of the checking. We did not test whether it would do as well writing these 506 lines itself. The person running the trial wrote the reference, the faults and Flatcode’s recent changes.

## Muse on Flatcode’s own code

We gave local Muse three changes to this repository through [muse_coder.py](../../tools/muse_coder.py). Claude Opus wrote each assignment, reviewed every diff and ran the checks. One coder wrote the code. For new behaviour, a second wrote the tests from the rules without seeing it.

| Job | First attempt | Accepted after |
| --- | --- | --- |
| Name commands with no business rule | Code correct. The tests did not compile. | Two test repairs. The finished tests catch 6 of 6 planted faults. |
| Write [`folder_children`](../../catalog/rust/storage/paths/lexical/folder_children.rs) and use it in two files | A missing type, then folder names with a trailing slash | One code repair, two repairs to the property check and two simplifications by the architect |
| Move the filesystem code out of an 837-line file | Every line moved unchanged | Three visibility and import fixes by the architect |

**Checks caught the logic bug.** Two example tests and the property check each rejected the trailing slash.

**Review caught a check that had stopped checking.** Asked to remove some arithmetic, Muse rewrote the property check so that about 99% of the generated names were `c`. It still passed. Reread a test after every repair, even when it is green.

**Muse writes more code than it needs.** Its first use of `folder_children` in one file was no shorter than the code it replaced. The architect cut it to two lines.

The largest job took 8 minutes while other checks were running, and used about 60% of the reply limit. These are three jobs chosen by the reviewer, so they show what is possible rather than a success rate.

## Grants trial

One run per path at `ba01029` with stock local Muse Glimmer 1.5 30B UD-Q4_K_XL (greedy, seed 505, low effort, 1,048,576 context, Q4 KV, DFlash2 draft 7). The app tracks donations with matching funds, campaign goals, transfers and payouts. We hashed the brief, hidden change request, reference calculator, 77 scoring histories and eight fault descriptions before the first model answer arrived.

Standalone Muse designed and wrote one `src/lib.rs`. Assisted Muse wrote a blueprint, then each command body in a fresh context. Both saw the same public examples. The assisted prompts also included blueprint syntax and method guidance. Failed scoring histories never went back to a model.

| Release | Path | Model calls | Output tokens | Hidden histories |
| --- | --- | ---: | ---: | ---: |
| First build | Standalone | 5 | 15,410 | 37/37 |
| First build | Assisted | 12 | 6,438 | 37/37 |
| Partial withdrawals | Standalone | 1 | 1,553 | 77/77 |
| Partial withdrawals | Assisted | 3 | 3,440 | 77/77 |

All final snapshots passed project tests and strict Clippy. Standalone compiled on its fourth repair. One earlier repair was lost because its edit did not match the file. Eight of nine assisted commands passed on the first attempt. The [call log](../../results/grants.csv) records output tokens only. Other builds shared the machine, so elapsed time is not reported.

**Interventions.** Flatcode rejected the required `MOVE` command because `move` is a Rust keyword. We fixed the generator during the trial and applied Muse’s existing design unchanged. The totals exclude one retry of 1,153 tokens and one unfinished retry, both caused by that defect. On the change, the runner supplied the old scenarios and then appended them again, which cost assisted Muse a 1,637-token redesign that remains in the totals. We also corrected how the runner finds a handler’s name. The model server also stopped once and was restarted with the same settings. The inherited runner allowed standalone one repair. Before seeing assisted results, we raised its limit to the assisted path’s number of calls.

**Fault detection.** Each app’s own tests caught the [same four of eight faults](../../results/grants-faults.csv). Both missed a 201% match rate, a transfer between pools, closing at exactly half the goal and paying from an open campaign. The public examples reach none of those rejections or limits. The assisted app had only the public examples as application tests. Standalone Muse wrote three more tests, which found no additional faults.

**Found after scoring.** A pledge of 2^63 cents at 200% makes the standalone app wrap the match to zero. The assisted app and the reference award the one cent available. No model saw this case, and it is outside the scores.

**Maintenance review.** The assisted change added a 34-line `reduce.rs` and left every other handler byte-identical. Standalone added 82 lines to the same library, now 653 lines including tests. Its handlers repeat balance checks before each write because it has no shared rollback. This was an unblinded review of one pair.

### Grants retest

We repeated two parts of the trial after adding [rules, scenario gaps and `flatcode merge`](architecture-model.md#wire-commands-to-handlers). The model settings, hidden histories and faults were unchanged. We already knew the first results, so this shows the changes work, not that they generalise.

| Change request | Model calls | Output tokens | Hidden histories |
| --- | ---: | ---: | ---: |
| Whole blueprint rewritten | 3 | 3,440 | 77/77 |
| Only the additions, merged | 2 | 966 | 77/77 |
| Standalone, for comparison | 1 | 1,553 | 77/77 |

Of the 3,440 tokens, 1,637 came from a runner defect. The fair comparison is about 1,800 to 966.

**Scenarios written from the rules.** A fresh Muse context saw the brief, public examples and gap report, but no code or faults. It wrote 17 scenarios in 4,292 tokens. With replies taken from the reference, both finished apps passed all 17 and detection rose from four to six of eight faults. The transfer between pools and the exact half-goal limit are now caught. The 201% rate and payment from an open campaign are still missed.

**Expected replies need checking.** Muse’s own replies matched the reference on 233 of 246 steps. The 13 errors fell in three scenarios. One of them was meant to test the match rate limit, and the gap report still listed its command afterwards.

## Harbour trial

One standalone run and two Flatcode runs on an app Muse had not seen, with the grants model settings. A harbour office books berths, holds deposits and sells fuel through 19 write commands and six queries. The later request adds a `SHIFT` command and limits each owner to two live stays. We hashed the brief, reference, 85 scoring histories and 12 fault descriptions before the first model call.

| Path | Release | Model calls | Output tokens | Hidden histories |
| --- | --- | ---: | ---: | ---: |
| Standalone | First build | 6 | 16,411 | 41/41 |
| Standalone | Change | 5 | 7,726 | 44/44 |
| Flatcode, first run | First build | 31 | 25,196 | Did not compile |
| Flatcode, second run | First build | 28 | 20,826 | 41/41 |
| Flatcode, second run | Change | 11 | 10,520 | 44/44 |

**Flatcode’s first run failed.** One of 19 handlers still did not compile when the attempts ran out, so the change was never tried. Most errors had one cause. Flatcode passed the ID in as `berth`, and Muse gave the loaded row the same name. ID arguments now end in `_id`. The design also lacked a stored flag for “has no live stay”. Our test runner made it worse, because one broken handler hid the errors in the next. After the score we stopped a call that was comparing scenarios with an out-of-date binary. It is not counted.

**The second run was not blind.** We wrote its fixes after seeing the first one fail. They were the `_id` names, a review of the design for missing stored fields, components shown in each assignment and a runner that sets a broken command aside. We also restarted it once, after three calls that remain in the log, because the runner discarded a useful review over an incomplete `[defaults]` section. Standalone had one untouched attempt. This shows the fixes work here, not that Flatcode wins on new apps.

**Test strength.** Each app’s own tests faced the [same 12 faults](../../results/harbour-faults.csv).

| App | Faults caught | Missed |
| --- | ---: | --- |
| Standalone | 7/12 | 1, 3, 5, 6, 7 |
| Flatcode, second run | 10/12 | 3, 7 |

Both missed a `LEAVE` charge rounded down and an order for reserved fuel. Muse’s rounding scenarios happened to divide evenly. From the rules alone it wrote 105 scenarios for the first build and left no gaps in the report. The reference agreed with 559 of its 563 replies. A fresh context found and corrected the other four from the brief.

**Tested component.** Muse described the calculations it needed, was offered 21 components and chose only `ceil_product_ratio`, which `LEAVE` calls. In the first run it wrote its own rounding.

**Review.** The change rewrote three Flatcode handlers, added a 53-line `shift.rs` and left the other 16 identical. The longest handler file is 53 lines. One oddity survived, `order` stores `cost / litres` instead of the tank’s price, which gives the same value.

**What only standalone missed.** Its tests also let through a draft equal to the berth’s depth, a sale during a live stay and shutting an occupied berth.

**Found after scoring.** Standalone’s `LEAVE`, `CANCEL` and `PUMP` add the full amount to the owner’s balance before subtracting the charge. Near the `u64` limit they refuse requests whose final balances fit. We found this by reading the code, and no hidden history covers it. The second Flatcode app handles all three. The library is one 1,280-line file, tests included. The [call log](../../results/harbour.csv) lists every counted call.

### Harbour in sections

A stronger model wrote one blueprint and a brief for three sections from the public harbour brief alone. Muse built it twice with the same blueprint, settings and attempt limits. One run built, tested and corrected each section before the next. The other wrote all 19 handlers, then all its tests. Only the section run saw the architect’s notes on what to test, because they are part of delegating.

| Run | Model calls | Output tokens | Hidden histories | Named tests | Faults caught |
| --- | ---: | ---: | ---: | ---: | ---: |
| In sections, first build | 36 | 39,717 | 41/41 | 186 | 10/10 |
| All at once, first build | 25 | 16,506 | 39/41 | 121 | 8/10 |
| In sections, change | 8 | 16,305 | 44/44 | 249 | 12/12 |
| Regrouped into three files, change | 8 | 14,788 | 44/44 | 237 | 12/12 |

The [faults](../../results/harbour-faults.csv) are the same 12, and two apply only after the change. All at once missed a `LEAVE` charge rounded down and an order for reserved fuel, as the second run did. The author of the blueprint and notes had not seen the faults or hidden histories. After the first build we adopted sections and skipped the all-at-once change.

**Both failed histories have one cause.** The all-at-once `PUMP` saves the vessel under its owner’s ID when an order closes, so the vessel still appears to have an open order. Its tests check the order, tank and account afterwards, but never the vessel. The section notes asked for a second order after a full pump, which exposes it.

An app restart stopped the all-at-once run during a call that returned nothing. We resumed it from the same files. Scoring then deadlocked on a long history, so the runner now reads histories from a file. Neither changed a prompt or the code.

**Shared code.** Both changed apps handle refunds near the `u64` limit. With one file per command, the discount was written in `book.rs` and again in `shift.rs`. We then grouped the first build into three files and repeated the change. Muse was told to write the discount once and did so as a private `stay_price` helper.

**Folders.** We applied a layout with three folders and eight business files to that app. Flatcode moved its 20 commands, made `stay_price` a shared function in `stays/pricing.rs` and added the import. `lib.rs` fell from 366 lines to 15 because generated session, table and dispatch code now has its own folder. The app still passes its 237 tests, strict Clippy and all 85 hidden histories. Its scenarios were one generated file of 12,977 lines. They are now 3,309 lines in 11 files that mirror `src`, written as input and reply pairs. Muse has not yet written code in this layout.

## Freight trial

One assisted build with stock Muse Glimmer 1.5 30B UD-Q4_K_XL (greedy, seed 505, low reasoning, DFlash2 draft 7). The architect supplied the [initial blueprint](../../examples/blueprints/freight.toml), service signatures, protocol, independent Python calculator and test designs. Flatcode generated dispatch, typed handler stubs, pricing components and checks. Muse wrote the business services, journal, handlers and service tests.

| Release | Histories passed | Commands checked | Change to existing application code |
| --- | ---: | ---: | --- |
| Orders, prepaid credit and stock | 44/44 | 11,122 | Initial build |
| Refunds and rerouting | 45/45 | 11,139 | None, two new handlers |
| Transfers with partial arrivals | 46/46 | 12,955 | One session field and its initializer, four new files |

Each release replayed 40 seeded histories (1410–1449) plus directed cases. We checked every reply and the journal across a restart. We corrected a harness split that sent an extra blank command after the six-command overflow case and rescored. Separately, the same journal survived both upgrades and a final restart in 12 variations of one order flow and 40 mixed histories built from the same seeds.

Six architect-defined scenarios vary one resource with a single success threshold. The [helper](../../tools/console_scenarios.py) searches the independent calculator for the first success and checks both neighbours too. All 18 cases passed. Each of seven targeted faults compiled and changed an observable reply. Cargo caught funding, receipt capacity and a tied price revision. The boundary checks caught the first two plus reservation, refund, rerouting and shipment faults. This is targeted coverage. A separate replay of the missed lending bug caught it at 85 cents, with 84 and 86 unaffected.

Muse corrected a quote type mismatch after compiler feedback. The architect repaired a test with an impossible input, a zero default capacity, journal handling and a lint, and qualified an ambiguous edit. The original single-writer app clones entire collections to keep rejected operations from changing state. This build had no load test, crash-safety evaluation or unaided control.

### Freight transaction replay

The first implementation copied every wallet, order and stock record before deciding whether to accept a booking. In a separate engineering pass we added [sparse transactions](../../catalog/rust/storage/records/transactions/sparse_transaction.rs) for stock and wallets. Each writer stages only edited values. Orders change directly after all checks succeed. A rejected booking discards the stock reservation when the wallet cannot cover it. We also removed the copy before a direct tariff update.

| Customers | Rejected booking, original → revised | Credit, original → revised |
| ---: | ---: | ---: |
| 10 | 316 → 312 ns | 94 → 107 ns |
| 1,000 | 1,600 → 304 ns | 1,271 → 84 ns |
| 10,000 | 19,495 → 251 ns | 18,369 → 85 ns |

One local release build per version, original first. Each cell reports median time per command across nine batches of 1,000 calls through the generated dispatcher. At each size we populated wallets with one cent each, tried to book ten units at seven cents using wallet 1 and credited wallet 2. We checked each reply, final stock and wallet 2. The timed section excludes setup, journal writes and disk sync. Small differences may be noise.

The revised third release passed the same 46 histories and 52 upgrade runs from the original first two releases. The combined checks still caught 7/7 targeted faults. Separately, the component tests compared 4,096 four-operation sequences against a full-copy reference for both commit and rejection. The exclusive borrow protects a single in-memory map. Shared interior state, panics during commit and crash recovery are outside this guarantee.

### Ministral freight retest

One local run per workflow used the [same model settings](#ministral-handler-diagnostic) and freight rules. The standalone model wrote the entire Rust library and unit tests. Flatcode received an architect-supplied design, generated the session, parser and transactions, and supplied selected record interfaces for each handler. The replay driver handled disk writes and restarts in both paths. Each path received one compiler feedback pass. Model calls and guidance differed.

| Workflow | Build after feedback | Original histories after intervention | Extra edge cases after intervention |
| --- | --- | --- | --- |
| Standalone | 3 errors | 0/46 | 0/16 |
| Flatcode with 15 handwritten handlers | 14 errors | Unrun | Unrun |
| Flatcode with 11 write handlers and 4 generated reads | 3 errors | 3/46 | 6/16 |
| Separate reviewer implementation using the same scaffold | Passed | 46/46 | 16/16 |

**No model submission earned a runtime score unaided.** The standalone diagnostic used cloned order reads to resolve borrowing. It expected a separate shelf setup command and a query prefix. The revised assisted diagnostic cloned two order values and removed a second stock update referencing a nonexistent field. That removal changed logic. Faults included duplicate bookings, releasing quantities instead of money and rerouting to the same depot.

The revised workflow used earlier failures to simplify prompts, specify defaults and [generate read views](architecture-model.md#wire-commands-to-handlers). Its first build had 10 errors, down from 60 in the initial assisted workflow. The five architect scenarios rejected the patched submission on two rules. We then added zero-value coverage and checked stock after refunds in the [freight blueprint](../../examples/blueprints/freight_tables.toml). The extra stock check caught a deliberately reintroduced reservation error. Those later checks are excluded from the trial scores.

#### Command guard replay

We replayed the same 62 histories after adding [command guards](architecture-model.md#wire-commands-to-handlers). Keeping the earlier assisted diagnostic handlers unchanged isolated the effect of regenerating the scaffold. They passed 5/46 original histories and 6/16 extra cases, up from 3/46 and 6/16. The reference retained 62/62.

One fresh Ministral run received the generated preconditions with each assignment. After one compiler feedback pass there were eight errors. Making scalar table records copyable removed two ownership errors when we regenerated the scaffold. The submission still failed to build. In a diagnostic copy we removed six redundant `.ok_or(())` conversions in the arrival handler. The copy passed 16/46 original histories and 9/16 extra cases. Of the 37 failures, the first mismatch occurred on rerouting 19 times and sending stock 9 times. These counts describe symptoms and can include earlier state errors.

The diagnostic copy passed four of seven architect scenarios. The suite caught invalid rerouting, a rejected refund and a failed booking at zero price. All seven passed on the reference. No new standalone run was made.

### Ministral handler diagnostic

We gave `unsloth/Ministral-3-14B-Instruct-2512-GGUF` (IQ4_XS, greedy, seed 505, 32,768 context, Q8 KV) the original three Muse briefs for eight operations on the existing freight services. Each request started fresh. This tests integration only. The original brief omitted the quote return type. The model guessed a result object, invented methods and supplied forbidden helpers. Extracting only the requested functions left nine compiler errors.

After one model revision with diagnostics and type guidance, three errors remained. We made two bindings mutable and compared the cancelled count with zero. All 21 inherited tests passed, strict Clippy flagged an unused mut and **43/46 histories failed**. The first wrong replies concerned stock levels (19), cancellations (14), rerouting (6), transfers (3) and booking (1). A wrong stock level can reveal an earlier failed write.

On the revised transaction scaffold we tried one handler per request. The combined build produced 19 compiler errors, including 11 attempts to negate a commit returning unit. Narrower method lists, explicit return types and clearer business rules together reduced the count to eight. That build still failed.

We then installed each final answer separately into the working app. Booking, rerouting and sending failed to compile. The other five passed the original 46 histories in isolation. Ten additional diagnostic cases selected after inspection exposed two failures. A rejected refund changed inventory when the wallet overflowed, and a transfer arrival rejected the largest valid quantity. Shipping, cancellation and transfer lookup passed all sampled cases. The unchanged app passed every case. These observations cannot isolate the effect of prompt wording or establish a model ranking.

## Lending desk trial

One local run used stock Muse Glimmer 1.5 30B UD-Q4_K_XL with the power auction settings. The architect supplied the [blueprint](../../examples/blueprints/lending.toml), service boundaries, protocol and an independent Python reference. Muse filled Rust modules and later supplied targeted edits. Flatcode generated the console, records, tariff selection and pricing tests from the declared charges.

| Release | Command histories passed | Commands | Recovery checks | Application source files changed |
| --- | ---: | ---: | ---: | ---: |
| Loans, wallets and reservations | 55/55 | 10,417 | 5/5 | 9 initial |
| Freeze and thaw | 56/56 | 10,438 | 5/5 | 5 |
| Renewals | 57/57 | 10,461 | 5/5 | 5 |

Each release ran directed cases and 50 seeded histories (9900–9949) across restarts. The evaluator compared replies and journal contents. Recovery covered a torn tail and four invalid complete records. Twelve additional histories reopened the same journal across all three releases. Each snapshot passed formatting, strict Clippy, offline Cargo tests and Flatcode verification.

**Assistance.** Cargo fixed two lints. The orchestrator chose non-truncating journal opens, wired enum variants, fields, reporting and renewal reset, and removed a stray borrow after a failed freeze guard and model retry. It restored one missing opening bracket in the scenario JSON. The eight scenarios contained 110 commands. The [console helper](../../tools/console_scenarios.py) recorded replies from the same independent reference used for scoring. The calculator was written specifically for this app.

**Fault replay.** Each separately compiled fault changed at least one witnessed result. Cargo caught setup fee, membership, tariff tie and renewal overflow faults. The restart scenarios caught the first three plus queue priority, return, freeze and journal faults. Neither caught rejection of an exact-balance debit. The broader evaluator included an exact-balance case.

**Maintenance.** The journal, tariff service and console stayed unchanged. Both upgrades touched protocol, dispatch and reporting. The largest application source file was the 131-line parser. Startup still replays the entire journal, and price lookup rebuilds the latest-rate index. This single-writer trial leaves concurrent access and large histories untested.

## Power auction trial

At `ace6819`, stock local Muse Glimmer 1.5 30B UD-Q4_K_XL used greedy decoding, seed 505, low effort, 1,048,576 context, Q4 KV and seven DFlash2 draft tokens. One assisted path, no retraining or control. The architect supplied interfaces, prompts, rules and examples. Flatcode generated records, revision selection, three typed assignments and protected fixtures. Muse wrote the business functions, parser, state, dispatch loop, CLI and integration tests. Both upgrades modified the same project.

| Release | First executable result | Final histories | Verified tests | Application source files changed |
| --- | --- | ---: | ---: | --- |
| Auction and undo | Duplicate modules blocked compilation | 114/114 | 36 | 8 initial |
| Renewable priority | 114/114 | 114/114 | 38 | merit |
| Minimum quantities and setup fee | 95/114 | 114/114 | 42 | eligible, clearing, settlement |

Each release replayed 14 directed histories and 100 seeded histories of 60 operations alternating with queries (Python Random seed 4298). The separate calculator rebuilt state from surviving writes. The 12,076 output lines per release are correlated. All final snapshots passed formatting, strict Clippy, offline Cargo tests and Flatcode verification.

**Assistance.** A narrower prompt fixed the entry point. Eight of 23 initial integration tests failed. The evaluator recalculated expected values from the specification, including rejection of two-digit boolean flags. On the last upgrade we updated obsolete answers and corrected one new arithmetic error. The first implementation omitted the fee on positive quantities at zero price (180 wrong lines). We clarified the rule, added a public example and asked Muse to redo settlement. Final scores include that feedback.

**Maintenance review.** Revision selection precedes filtering. The undo log records prior limits and the largest application source file was 95 lines. Dispatch still scans bid history on every query. The fee change required editing many expected totals across unrelated tests. A test labelled as checking total saturation already saturated the first award, so it cannot isolate addition overflow.

**Fault replay.** All 12 separately compiled changes altered CLI output. Project tests caught price ceiling, withdrawal, green ranking, multiplication overflow, setup fee, shared limit, minimum size, ID ordering, undo, signed input and revision tie faults. Only spending capacity on a skipped bid survived. A separate same-plant regression detected it after scoring. These are selected faults in a small in-memory CLI.

## Architect-led warehouse retest

At `f9982e2`, GPT-6.3 Astra high planned a third implementation from the original brief and launcher without the earlier sources or fault list. The orchestrator knew the prior results, translated the design into assignments and planned later changes. The same stock local Muse model and [settings](#warehouse-trial) handled one file at a time. The Flatcode blueprint supplied the quote type and latest-price service. The module interfaces and test assignments were written separately. This trial changes several factors at once.

**Results.** The [three releases](../../results/warehouse-architect-releases.csv) matched the earlier 29/29, 38/38 and 47/47 with the shared literal `e` prefix. The original numeric-first checker passed only the empty case. We reused the same reference, command histories, race checks, upgrade paths and fault witnesses. All snapshots passed formatting, locked offline tests and strict Clippy. We enabled rusqlite’s checked `fallible_uint` conversions for the architect’s unsigned interfaces. The trial manifest and lockfile differ from the generated scaffold. These are Cargo results, not certification of the application.

**Interventions.** The original integration suite caught billing for unshipped units and losing revenue after cancellation. The orchestrator explained the rule, flagged a redundant stock lookup and independently checked Muse’s corrections to three mistaken test expectations. Both upgrade test files contained substitute implementations. We removed those copies, bound the tests to the real Depot and matched the old-store fixture to the actual schema, preserving assertions. For duplicate quarantine requests, Muse used a conflict-handling hint and the versioned editor to fix one function.

**Faults.** Two replays detected the [same ten fault descriptions](../../results/warehouse-architect-faults.csv). Each compiled copy failed a case passed by the clean app. The over-receipt mutation had to relax both Rust and SQL checks. Only the generated price test detected a tie reversal. Only the quarantine scenario detected the relaxed reservation limit. In a subsequent diagnostic we kept zero-stock rejection and allowed reservations up to two units over positive availability. The independent witness failed while the entire project suite passed. This extra fault is outside the original ten.

**Maintenance review.** Purchasing, fulfilment and the original integration tests were byte-identical across releases. Transfers stayed unchanged when quarantine arrived. Both changes touched storage, parsing, dispatch, queries and the dashboard, plus module registration. The final dispatcher had 104 lines. The largest backend file was the 356-line parser. The app had 1,491 non-test lines and 876 test lines excluding the launcher and generated library. Smaller files came with more code, duplicate savepoint handling and some SQL errors treated as missing data. Headless layout required 540 points at 440 and 1,265 at 1,200. No interactive usability claim follows from rendering.

## Warehouse trial

At `48cf724`, one stock Muse Glimmer 1.5 30B UD-Q4_K_XL run per path used the [EV trial settings](#ev-charging-trial). Both got the same Rust manifest, terminal and egui window driver, business brief and two successive policy changes. They wrote their own dashboard, storage, command handling and tests. Only the assisted path received catalog offers, blueprint generation, indexed project maps, impact and diagnostic context. The harness requested whole changed files. No retraining or hidden case feedback.

**Protocol and help.** The brief, changes, scoring and fault descriptions preceded design. Both models took `e` in `e PRICE sku revision cents` literally. Our original numeric-first checker passed only the empty case at every stage. We recorded [both results](../../results/warehouse-releases.csv) and replayed with only the prefix added. The shared headless driver needed to clear discarded texture updates. Batch input moved from pipes to files after a blocked write. Expectations stayed fixed.

Plain Muse repeated a lint failure after three repair attempts. We replaced two deprecated egui ID calls with the compiler’s suggestion. Assisted Muse corrected its blueprint from a key-type diagnostic. It then copied the price service and records. We explicitly requested imports before transfers and confirmed both later versions called the generated service. Cargo repairs by release were 3/0/0 plain and 3/1/1 assisted. All six snapshots passed formatting, project tests and strict Clippy after repairs.

**Regression checks.** Each stage retained earlier scenarios. The final 47 comprise 10 targeted and 24 seeded command histories (11,547 commands together), five oversubscription and five duplicate-write races with 16 threads each, a process kill after acknowledgement, a store upgraded through all three binaries and a two-width egui smoke test. The smoke test measures rendering only. A separate headless layout probe measured plain’s horizontal extent at 1,605 points and assisted’s at 525 in a 440-point window. Only assisted fit at 1,200. We did not grade interactive usability.

**Test strength.** Each [fault](../../results/warehouse-faults.csv) was mapped to the final source after generation. Each modified copy compiled and failed an independent example the original passed. Tests included inherited checks. Both missed over-receiving, over-reserving and leaking holds after cancellation. Assisted caught the wrong winner for equal price revisions but missed an incorrect refund. Plain did the reverse. Matched descriptions do not guarantee equivalent difficulty across implementations.

**Maintenance review.** Both paths changed the dashboard and the same large business file at each stage. Plain used SQLite transactions and mixed SQL with business decisions. Assisted used named records but cloned all state, including event history, before each new write. Its generated layer handled one price-selection rule. Both retained a single write handler over 350 lines. This unblinded review of one pair gives no evidence of an overall maintainability advantage or a limit on what Muse can build.

## EV charging trial

At `98caeeb` we froze the task, maintenance request, [examples](../../examples/checks/meter.toml), reference program, scoring and 12 fault descriptions before design. One run per path used stock Muse Glimmer 1.5 30B UD-Q4_K_XL locally, temperature zero, seed 505, low effort, 1,048,576 context, Q4 KV and DFlash2 with seven draft tokens. Calls ran serially. Each path saw the same initial specification and later changed its own app. The assisted designer also saw catalog options and chose a latest-session service and tiered charging helper. Verus verified the helper’s single-tier specification only.

**Correctness.** We scored executable status and stdout against 20 fixed and 180 seeded cases per stage, plus a separate 100,000-record report. First submissions and final builds matched everything. Neither received independent feedback. Both first submissions at both stages failed their own tests. Each finished after three repairs in total with passing tests, formatting and strict Clippy. Plain fixed two mistaken expectations and a lint. Assisted corrected two expectations during the build and needed two attempts during maintenance after one repair introduced another wrong expectation.

**Fault detection.** All [24 modified copies](../../results/meter-faults.csv) compiled and failed an independent case that the clean binary passed. Exact edits were mapped to each implementation after coding. Witness numbers start at zero. Plain had 25 project tests and assisted had 34 including inherited tests. Both caught 12/12 without the portable file. Assisted had that file during development. We added it to a copy of plain only for diagnosis. Its 13 tests detected the same five faults in each app, covering tie order, stale records, voiding, a tier boundary and a wrapping sum. This comparison cannot isolate how having those tests affected design.

**Maintenance review.** Plain kept the fee and daily reset in pricing, though it called the higher rate “discounted”. Assisted used clearer rate names and tested exact printed bills across multiple accounts, but its report tracked daily fee state while pricing applied the fee. Plain changed one file and assisted changed two. This was an unblinded review of one pair. The [measurements](../../results/meter.csv) count formatted source lines including inline tests. Assisted wrote 434 lines versus 541, but shipped 595 including the library. Design is included in build usage. Both paths returned whole changed files. The two assisted reporting retries alone cost 3,746 output tokens. These local measurements include no API fees.

## Direct service retest

At `cfeeb1f` we repeated the [food-bank trial](#food-bank-build-and-maintenance) with the same model, settings, task, maintenance request, 194 independent cases, 12 fault descriptions and review rubric. Both designers started fresh. Plain reproduced the original source byte for byte. The assisted designer saw a [direct service example](../../examples/blueprints/direct.toml) and the same four catalog searches as before. It initially copied “optional components” as a TOML key and invented two unsupported patterns. We revised the guidance to show a valid empty component list and the engine’s supported patterns, then requested a fresh design. We did not edit the model’s blueprint or application.

**What changed.** Muse chose direct services for current requests and stock, both backed by `latest_by_key`. The scaffold dropped from 29 files to 17 and from 14 inherited checks to five. Muse added two forwarding functions but removed the second pass over charges and the leaking test fixtures. After maintenance, `src` contained 677 lines including 534 model-written lines, versus 818 including 480 model-written lines previously. Plain had 544 lines. Both changed allocation and pricing. Assisted also updated its pipeline tests in `main.rs`.

**Correctness.** Both initial and revised executables passed all 194 cases before test repair. Plain passed all project checks on each first attempt. Assisted initially expected 123 cents for 20 units instead of 119, then tried to construct `u64::MAX + 1` in a maintenance test. Each took one correction using Cargo diagnostics. Both finished with passing tests, formatting and strict Clippy. In the unscored blank-line check, assisted accepted a nonbreaking space and plain rejected it.

All 24 [faulty copies](../../results/pantry-direct-faults.csv) compiled and failed an independent case. Each project caught 10/12. Both missed a wrapping hub total. Only plain missed the oldest stock revision winning. Only assisted missed filtering cancellations before choosing the latest request. The original assisted app caught the overflow through a helper that this design omitted.

**Maintainability.** Two fresh GPT-6.2 Sol reviewers received anonymised code in opposite orders. Using the five axes below, both scored plain 3/4/3/3/4 (17). They scored assisted 4/3/3/4/4 (18) and 4/3/4/4/4 (19). They preferred the boolean cancellation field, shared selection and exact pipeline outcomes. Plain separated eligibility more clearly. Reviewers could infer the architecture, and the unchanged plain app scored 18 twice previously. These are subjective assessments by one model family.

**Cost and performance.** [All turns](../../results/pantry-direct.csv) total 6,620 input and 7,361 output tokens for plain versus 20,397 input and 10,640 output for assisted. Excluding the abandoned design gives 19,235 input and 9,153 output, still more than plain. Model time was 259 versus 461 seconds. The assisted design was retried after a prompt change, so this measures a development iteration. The benchmark recorded [paired medians](../../results/pantry-direct-runtime.csv) of 56.7 and 66.2 ms. For a like-for-like comparison with the previous architecture, we [rotated all three release binaries](../../results/pantry-rotation.csv) through each run position, with three warmups and 12 measured runs each. On the same 100,000 lines all outputs matched the independent reference. Medians including process startup were 57.2 ms plain, 66.3 ms with workflows and 64.8 ms with direct services. Timings from different sessions varied substantially.

## Portable regression replay

After the direct service retest, we generated [public input and output checks](architecture-model.md#portable-command-line-checks) for request revisions, stock revisions and capped charges. The same 20 tests passed on both unchanged revised apps. Both passed formatting, strict Clippy and their original tests with the extra file present.

We reapplied the [original faults](../../results/pantry-direct-faults.csv) individually. All 24 copies compiled and reproduced the same first independent failing case. On **each** app, the generated tests alone caught 8/12, including six already caught and both misses. The original tests alone caught 10/12. Together they caught 12/12. The [replay data](../../results/pantry-behavior.csv) records the zero-based witness, detection flags and failing test names.

We chose the rules after seeing the failures. This measures regression coverage. It leaves the original comparison intact and adds no new model, speed or maintainability measurements.

## Food-bank build and maintenance

At `505669d`, stock Muse Glimmer 1.5 30B UD-Q4_K_XL designed two Rust command-line apps from the same specification. Each started in an empty directory with a separate prompt. Both read revisioned requests and stock snapshots, assigned scarce stock in priority order and printed itemised charges and hub totals. Each then changed its own app to require full fills for priority 9, waive the fee on partial fills and reduce the second tier price. Neither saw the independent answers. No training or decision helper ran.

The assisted designer saw an example blueprint and four architect-supplied search descriptions with [component evidence](#catalog-snapshot). It wrote a valid plan on its first attempt. The generated library passed 14 checks. The executable called both latest-revision workflows and used all three selected helpers for revision selection, tier pricing and capped totals. Verus verified the supplied band calculation in isolation. The app chose the rates. The plain designer chose its own modules and algorithms.

**Correctness.** The frozen suite checked exact exit status and stdout on 18 edge cases, 16 invalid inputs and 160 shuffled histories (seed 29483). Both first executables and both revised executables passed all 194 cases. Only the assisted test build failed initially. Muse repaired two lifetime errors and reference type mismatches in one turn using Cargo output. Both projects then passed their tests, formatting and strict Clippy. A later unscored check found both rejected a line containing only a nonbreaking space. The spec required ASCII field separation but left the meaning of blank lines ambiguous.

**Fault detection.** We froze 12 fault descriptions before implementation, then adapted the edits to each revised project on disposable copies. All 24 mutants compiled and failed an independent case. The [fault table](../../results/pantry-faults.csv) shows detection by each project’s own tests and the first independent witness (zero-based). Plain caught 10. Assisted caught 11, including a reversed stock revision comparison in a generated service and a wrapping sum in a catalog helper. Only plain caught filtering cancellations before choosing revisions. Faults span business and reusable code. This measures the whole suite, including inherited tests, on selected changes.

**Maintainability.** Two GPT-6.2 Sol reviewers inspected anonymised business code and changes in opposite orders, then inspected the full source. Both gave plain 4/4/3/3/4 and assisted 3/3/3/3/4 for readability, separation of concerns, avoiding duplication, test clarity and ease of change, each out of four. They shared a model and could infer the architecture. Both changes touched only allocation and pricing. Plain duplicated revision selection. Assisted centralised that rule but collected every charge for a second pass and used `Box::leak` in two test helpers. Neither model wrote a complete multi-hub acceptance test. The assisted app had 480 model-written source lines and 818 including generated code under `src`, versus 544 plain, counting inline tests.

**Resources.** [All seven model turns](../../results/pantry.csv) used one local llama.cpp slot on a 32 GB M2 Max with 1,048,576 context, Q4_0 keys and values, seven DFlash2 draft tokens, low reasoning, temperature zero and seed 505. Design and build ran plain first, maintenance assisted first. Plain used 6,620 input and 7,361 output tokens over 243 model seconds. Assisted used 15,009 input and 8,717 output over 317 seconds, including 1,336 output tokens for repair. Input includes cached prefixes. Time excludes tools and grading. After unloading Muse, both release binaries produced the reference output on 100,000 lines (seed 248). [Ten alternating measurements](../../results/pantry-runtime.csv) per app after two warmups measured process start through captured output. Median times were 41.1 ms plain and 49.6 ms assisted. One pair cannot isolate the effect of showing verification results.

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

## Greenhouse admission scenarios

We froze the tour rules and two independent calculations before local Muse Glimmer 1.5 30B ran. The reference computed expected charges from the proposed inputs. A separate implementation supplied 144 constructed and 200 seeded acceptance cases. The two agreed on those 344 cases. Neither was given to the model.

The coder used 424 input and 954 output tokens. Its first draft failed to compile. The reviewer corrected the record path and borrowed iterator and simplified a nested condition. We then added import and borrowing hints to the handoff. A separate session used 404 input and 2,070 output tokens to propose 56 scenarios. Two repeated inputs and seven misleading cases were excluded. For example, some parties were too large to enter, so their tests could never check the claimed free ticket.

| Application tests added to five scaffold checks | [Planted faults detected](../../results/greenhouse-faults.csv) |
| --- | ---: |
| None | 0/9 |
| 47 reviewed model scenarios | 8/9 |
| Four selected by replay | 8/9 |
| Four plus one reviewer scenario | 9/9 |

We chose the nine faults after seeing the code. When a charge exceeded the numeric limit and a seat was still available, capping before the discount gave the wrong answer. The reviewer added a case combining those conditions after seeing the miss. All 344 independent cases passed on the clean full and reduced builds. This diagnostic measures these faults only. Reference development and review are additional work.

Replaying the two previously rejected water-credit inputs with the frozen calculation restored the site exactly at the cutoff and gave 51 cents for eleven units across two meters. Both generated assertions passed.

## Separate coding and test sessions

We froze 162 constructed cases and 200 seeded comparisons for water conservation credits. The generated workflow picked the latest reading per meter. The business function applied two credit bands, a multi-meter bonus, a minimum and a sort order. Stock local Muse Glimmer 1.5 30B ran in two fresh sessions. The test writer received the public interface and rules without source, diagnostics or independent answers.

| Assignment | Input tokens | Output tokens | Model seconds |
| --- | ---: | ---: | ---: |
| Business function | 427 | 596 | 14.94 |
| Business tests | 519 | 3,654 | 88.00 |

The coder's first body passed unchanged apart from formatting. We checked all 31 proposed assertions independently. Two of eleven tests had incorrect answers. One excluded a site exactly at the minimum. Another expected 53 cents where eleven units earned 42 plus a nine-cent bonus. We rejected both tests. The nine accepted tests, five scaffold checks and 362 independent cases passed. This was a supervised trial on one task with no combined-session control. The completed repair helper was also checked by replaying the saved response.

In a separate replay of the last parcel attempt, compiler and Clippy suggestions reproduced both previously reviewed fixes byte for byte. The new helpers made no model calls during replay. Neither tool resolves incorrect business expectations.

## Parcel refund workflow handoff

We gave stock local Muse Glimmer 1.5 30B a Rust library assignment. A parcel earns a refund after late fees. Contradictory records at the highest revision disqualify it. We supplied the blueprint, public and private function names, cap parameter and return type. The [handoff](architecture-model.md#hand-off-a-workflow-result) wired revision selection into the public entry. Only its processed output and the cap went to the worker's function.

We froze 132 constructed cases and 200 seeded cases before the first call. Each session started fresh with the same business rules and scaffold. We checked the business function independently even when model-authored tests failed. Prompt adjustments followed observed failures on this task.

The first response double-checked winners against the disputed IDs. One of nine tests incorrectly treated a newer revision as a conflict. We clarified the distinction. The second response removed the redundant check. Its tests reused a moved vector and expected 640 cents for day 14. We cloned the test input and corrected the expectation to 820 cents (1,000 less six fees of 30). All 30 tests then passed, including 16 scaffold checks.

The third prompt also reminded Muse about vector ownership and arithmetic. Muse calculated the boundary correctly but reused one moved record in a test and manually implemented ceiling division. We applied the compiler's clone suggestion in the test and Clippy's `div_ceil` suggestion in the function. All 29 project tests and 332 independent checks passed after those two edits.

| Prompt | Input / output tokens | Independent checks before edits | First project check |
| --- | ---: | ---: | --- |
| Wired workflow | 494 / 2,055 | 332/332 | Incorrect assertion |
| Clearer dispute rule | 527 / 2,317 | 332/332 | Test compilation failed |
| Ownership and arithmetic reminder | 555 / 2,204 | 332/332 | Test compilation and Clippy failed |

Each response used the supplied selection result without rebuilding revision selection. These are retries on one supervised task. There was no unwired control, separate test writer or measurement of long-term maintainability.

## Growers’ auction test selection

We froze the rules, callable interface, 401 independent cases (151 constructed and 250 seeded) and [eight fault descriptions](../../results/auction-faults.csv) before calling stock local Muse Glimmer 1.5 30B. Flatcode supplied revision selection. Muse's first solution passed but duplicated that logic. The reviewer supplied the generated call and removed the unused import. Muse revised the function and kept all 18 business tests alongside five scaffold checks.

A fresh session received the rules and interface. We rejected one of 26 proposals because it expected two crates left after selling all ten. Each accepted test passed independent review. We implemented the predeclared faults as individual edits to the integrated function before generating those tests. Every fault compiled and caused independent failures.

| Suite | Project tests | Faults detected | Clean independent checks |
| --- | ---: | ---: | ---: |
| Original | 23 | 7/8 | 401/401 |
| All approved additions | 48 | 8/8 | 401/401 |
| Automatic selection | 24 | 8/8 | 401/401 |

The [selector](../../tools/regression_selection.py) replayed saved proposals on disposable copies. Its single choice matched the earlier manual selection. This is a replay on known faults. The other 24 cases may detect different bugs. No original test was removed.

Build and repair used 1,855 input and 3,919 output tokens. Test generation used 630 input and 4,505 output tokens. Selection used local Cargo runs with no further model calls. This trial measures defect detection on one supervised library. It does not compare whole-project quality or cost against an unassisted coder.

## Cue desk regression tests

A supervised Rust app planned stage cues and payments. The architect selected components and helped integrate stock Muse Glimmer 1.5 30B's code. The original 84 project tests passed. On disposable copies we introduced [six faults](../../results/cue-desk-faults.csv) individually, rebuilt and reran the suite. The independent CLI checks caught each fault. All clean copies passed 18 examples, 34 invalid inputs and 100 seeded comparisons. There were no executable blueprint contracts.

Each test writer started from the original app's rules and interface in a fresh conversation, without source, existing tests, fault descriptions or reference answers. We reviewed expected results against the independent reference and checked invalid inputs against the rules. We excluded incorrect cases before applying additions. No production edits or retraining.

| Test pass | Accepted proposals | Input / output tokens | Faults caught |
| --- | ---: | ---: | ---: |
| Original project | — | — | 0/6 |
| Earlier manual pilot | 17/17 | — | 6/6 |
| Guarded workflow | 20/22 | 952 / 3,495 | 5/6 |
| Revised instructions | 36/37 | 989 / 4,802 | 6/6 |

The first guarded run confused arrival order with revision order and mishandled a disputed payment. After inspecting the miss, we requested multiple items on both sides of a cutoff and clarified revision and conflict handling. The second run still expected a match on an old title. The [reusable prompt](../../tools/regression_pass.py) leaves conflict precedence to the supplied rules. Counts cover generation only. These are repeated trials on one app with known faults, without a control for test count or a fresh holdout.

## Architecture specialist trial

We trained three small classifiers on the frozen `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` encoder. They review version history and changes, duplicate conflicts, and dependency scheduling versus queues. The 686-row training inventory includes renamed templates and earlier test prompts. Subsets overlap. A single encoding supports two general votes and at most one specialist review.

In the first 66 requests, letting a specialist resolve disagreements produced six incorrect pattern recommendations. We switched to vetoing concrete choices on disagreement. On 36 new requests this reduced incorrect pattern recommendations from four to two versus the general votes alone. We used all 102 to select a 0.96 cutoff for the lower of the two general softmax scores. That number is a filter, not an estimated probability of success.

| [48 fresh requests](../../results/architecture-decisions.csv) | Correct | Incorrect | Deferred |
| --- | ---: | ---: | ---: |
| Specialist review alone | 39 | 4 | 5 |
| Review with cutoff | 24 | 0 | 24 |

The cutoff withheld 15 correct decisions. Of the 24 answers, 22 named a pattern and two asked for clarification. One author wrote both requests and labels. This measures selection among eight patterns on short synthetic requests. It cannot establish production accuracy or application quality. The weights stay local.

We replayed five mixed requests then all 48 architecture requests at limits of 1, 2, 3 and 5 resident bundles. All eight bundles were used and the decisions matched across limits. Loads totaled 44, 9, 9 and 8 respectively. The replay reused request encodings. Load counts depend on request order.

## Art-fair design and build

Two supervised Flatcode iterations, with no baseline or training. Stock Muse Glimmer 1.5 30B UD-Q4_K_XL ran locally with a 1,048,576-token context, Q4_0 KV cache, DFlash2 up to seven drafts, temperature zero and seed 505. [Per-call counts](../../results/art-fair.csv) include failed replies. Cached input is part of input. Seconds cover model calls with returned usage, excluding builds and restarts.

We split the same CLI specification into parsing, booth assignment and payments. The automatic shortlist offered nothing for parsing, a best-fit pool for booths and capped totals for payments. Muse chose its own schema, services and modules. The harness supplied signatures and Cargo feedback. Neither run let the coder search. We cannot infer search savings from this setup.

1. **Late offers.** Muse first designed without offers, then finalized its blueprint with them. A workflow and step shared a name, so we qualified service lookups before implementation. The executable redeclared the library modules and duplicated the record types, selection logic and totals. Its 14 application tests ran twice. It passed the frozen checks after three build repairs.
2. **Early offers.** With revised design help and explicit library imports, design output fell from 4,544 to 1,177 tokens. The executable used all three generated services and both helpers. After three rejected replies containing `#[path]` we restarted with a specific diagnostic. Those replies alone cost 9,207 tokens. Both iterations needed repairs for test helpers returning references to owned inputs. The handoff now covers test registration and borrowing. Those last hints have not had a fresh build trial.
3. **Targeted repair.** Before either implementation we froze 12 examples, 14 invalid inputs and 100 shuffled cases checked against a reference (seed 9837). We scored stdout and exit status. The second app missed one invalid zone. On a copy we added a failing application test and clarified that zones contain ASCII letters only. The [Cargo helper](../../tools/cargo_feedback.py) returned the test and likely parser. Muse supplied a matching function in 155 output tokens. After independent review the editor replaced only its body. All 126 checks, formatting, project tests and strict Clippy passed. Replaying the earlier compiler and Clippy failures also returned their location and a related test. We have no paired estimate of repair savings.

For the final comparison, freeze a new spec and acceptance suite. Start both designers with empty directories and the same business rules. Give only the assisted designer Flatcode. Change the rules in each team's own checkout. Report first attempts, interventions, working changes, defect detection, actual component use and measured runtime. Have reviewers assess business naming, duplication, test clarity and ease of change without arm labels.

## Cold-chain build and maintenance

At `dd35a50` we gave stock Muse Glimmer 1.5 30B UD-Q4_K_XL the same Rust API and depot rules. Plain Muse started with an empty crate. For the assisted path the architect supplied a blueprint with six records, six workflows and 13 service steps. Muse chose optional components before generation. Both built audit, intake, routing and billing, then changed clinic fees and cross-depot eligibility in their own libraries. The brief, independent tests and fault conditions were fixed before application coding. Both had visible Cargo feedback. Independent checks stayed outside the repair loop.

One local llama.cpp slot on a 32 GB M2 Max used Q4_0 keys and values, 1,048,576 tokens of context, seven DFlash2 draft tokens, low reasoning, temperature zero and seed 505. The peak request including output was 11,398 tokens. [All turns](../../results/coldchain.csv) include prefix reuse, retries and catalog selection. Time sums server prompt and generation timings. Blueprint authorship, tool execution, restarts, grading and pauses are excluded. Some grading overlapped generation. The small time difference is inconclusive.

| Stage | Plain input (cached) | Assisted input (cached) | Plain output | Assisted output |
| --- | ---: | ---: | ---: | ---: |
| Build | 33,140 (14,507) | 64,709 (37,439) | 21,134 | 20,028 |
| Changes | 27,490 (14,957) | 10,762 (3,893) | 7,555 | 5,165 |
| Total | 60,630 (29,464) | 75,471 (41,332) | 28,689 | 25,193 |

**Interventions.** The harness initially stopped both paths on a duplicate lookup. We resumed both with a duplicate notice. Plain routing recovered. Assisted intake repeated its search again and failed to finish unaided. We restarted only that assignment with the same interfaces and no optional lookups. All failed turns count. Plain Muse could replace files or append tests. Assisted maintenance used versioned function bodies and test additions. Both retained the original test assertions. Plain routing dropped two comments.

**Discovery and repair.** Eleven catalog queries and selection cost 2,964 output tokens. Two choices duplicated existing blueprint dependencies. Muse reused capped totals and ceiling division, but missed the pool. It first rounded the product of cases and cents instead of rounding up pallet count before multiplication. Its tests caught this. A later single-test repair correctly changed 275 cents to 255 for 100 chilled cases. The editor rejected the whole function, costing another 2,191 tokens for a file rewrite. The updated editor accepted the original whole-test reply on a separate replay. Independent approval of the body reproduced the formatted file and the suite passed. The reported totals retain the rewrite.

**Checks.** Both libraries passed formatting, strict Clippy, their project suites and the independent checks. [Fault conditions](../../results/coldchain-faults.csv) invert a van eligibility decision or toggle the low bit of a charge on separate copies. One means a project test failed and an independent test witnessed the fault. A dash marks a later rule. Both missed maximum case count and lowercase `relay:` with exactly three spare spaces. Only assisted missed the cross-depot fault at the maximum case count. These probes cover two functions.

**Runtime.** [Sorted microseconds](../../results/coldchain-runtime.csv) use Rust 1.100.1 release builds after unloading Muse, one warmup and five timed calls per size. Each independent load had eight chilled cases, one accepted scan, one signed rate and one credit. All vans were local and eligible, with descending capacity by ID. The chain separately gave each load its predecessor as a dependency. Inputs were built before timing and every answer checked afterward.

| Median milliseconds at 2,048 loads | Plain | Assisted |
| --- | ---: | ---: |
| Intake | 1.61 | 2.17 |
| Routing | 84.81 | 75.16 |
| Billing | 0.95 | 1.01 |
| Dependency chain | 454.85 | 2.38 |

Plain Muse walked dependencies from every load. Generated scheduling avoided those repeated walks. Both routing implementations scanned the fleet for each load. Plain sorted candidates and assisted used a minimum. The plain billing calculation used standard integer arithmetic directly. The assisted version retained a general ratio helper with a multiplier of one.

## Stageworks build and maintenance

One paired local trial on a 32 GB M2 Max. Stock Muse Glimmer 1.5 30B UD-Q4_K_XL started from an empty Rust library or a Flatcode blueprint with four record types, four workflows, nine services and three application modules. Each path built production planning, billing and dispatch, then changed its own prices for matinees and eligibility for travelling crews. The same public API and rules applied to both. The assisted path received generated code, binding hints and a versioned function and test editor. The plain path could replace files or append tests. Both could read or search their own source. Known targets bypassed the decision model.

The [turns](../../results/stageworks.csv) include failures and repairs. Server time covers prompt processing and generation, excluding setup, blueprint preparation, Cargo, grading and pauses. Some grading overlapped inference. Local llama.cpp ran one slot with 1,048,576 tokens, Q4_0 keys and values, DFlash2 with seven draft tokens, low reasoning, temperature zero and seed 505. Each stage started a fresh conversation. Prefix reuse was enabled. No time or turn cutoff was set. Cached tokens are part of input. The longest turn used 14,935 tokens including output. The configured capacity says nothing about accuracy near one million tokens.

This was a supervised pilot. The plain build used Rust 1.95 initially. We reproduced both Clippy errors under 1.100.1 and pinned both paths to that version before accepting the core. Muse twice returned a bare filename while starting plain billing. We resumed from that path after allowing exact matches in the project inventory. Both attempts count. The assisted run took place between that pause and restart. We gave the coder only visible diagnostics. No person corrected the code.

Independent Rust tests cover history, search, dependency ordering, blocked work, conflicting records, payments, prices and assignments. In separate copies we changed one price by one unit or inverted one crew decision under a [specific condition](../../results/stageworks-faults.csv). A detection requires a clean baseline, unchanged test counts, a failing project unit test and an independent witness. The nine original probes were repeated alongside six new ones. They sample two functions. They say little about the rest of the library.

| Stage | Plain input (cached) | Assisted input (cached) | Plain output | Assisted output |
| --- | ---: | ---: | ---: | ---: |
| Build | 62,050 (35,105) | 72,087 (46,654) | 25,764 | 26,849 |
| Maintenance | 18,063 (7,206) | 15,964 (7,614) | 11,243 | 11,083 |
| Total | 80,113 (42,311) | 88,051 (54,268) | 37,007 | 37,932 |

Both first core submissions failed compilation. Plain Muse needed three repairs for the core, two for billing and none for dispatch. Assisted Muse needed one, five and two respectively. Maintenance needed two repairs plain and three assisted. These counts exclude lookups and rejected path requests. Each final test file retained the entire original as a prefix. A further diagnostic compared 66,150 prices and 774,900 crew decisions per library with separate reference calculations. Both matched. The extra grid is outside the 15 checks.

[Runtime samples](../../results/stageworks-runtime.csv) are sorted microseconds from release builds on Rust 1.100.1 after unloading Muse. We discarded one warmup and took five measurements per size. The chain requires each job to follow its predecessor. Billing uses independent jobs with one approved quote and one payment per job. Inputs were built before timing and all output waves and balances checked afterward. These are targeted diagnostics chosen after inspecting the code. They do not measure overall application speed.

After generation we replayed four assisted billing repairs with the single-case editor. The bodies totalled 4,221 characters versus 26,461 for the test files. Each formatted file matched the corresponding full replacement. This measures edit size only. The live run includes the full cost of those retries. Public policy import hints, borrowed-map examples and automatic single-case lookup were added after observing these failures. The scores do not credit those changes.

### Stageworks replay

The [runtime rows](../../results/stageworks-runtime.csv) starting with `replay-` come from a separate run using the same release settings, sizes and five-sample method. We timed both saved libraries and a hand-integrated copy of the assisted library. We pinned `data.saturating_totals@0.1.0` and `data.best_fit_pool@0.1.0` in that copy. No model ran.

| Median milliseconds at 2,048 jobs | Plain | Assisted | Assisted with new components |
| --- | ---: | ---: | ---: |
| Billing | 2.12 | 7.55 | 2.68 |
| Crew assignment | 76.57 | 86.30 | 2.10 |
| No eligible crew | 20.59 | 27.53 | 20.62 |

Billing groups agreed, unreversed payments before subtracting them. Capping nonnegative totals preserves the zero floor for any charge that fits in a `u64`. Crew assignment uses a single wave of one-unit jobs with an equal number of available local crews. Capacities descend from the job count to one in ID order. All venues match or none do. We checked every assignment and balance outside the timed section. The no-match case still scales quadratically.

The updated project passed the same 15 independent tests and price and eligibility grids. All 15 mutations triggered both project and independent tests. Separately, we ran the single-test repair helper on four saved billing failures with the final reviewed body as the proposal. All four reruns passed and reproduced the same formatted file. This checks routing and application of a known correction. Live repair quality remains unmeasured.

## Rental build and maintenance

At `b07550d` we gave the same stock Muse 1.5 30B GGUF the same tool-hire specification. One arm started with an empty Rust crate, file listing, reads and grep. The other received a generated library with version selection, conflict detection, search, a registered billing module and boundary-test guidance. Its first lookup went through the navigation model. On maintenance, the editor opened the known function directly. Both arms had to change their own implementation and add tests. Only visible Cargo feedback was returned. No human fixed the submissions.

We ran one local llama.cpp server at a time, low reasoning, temperature zero, seed 505, one slot, a 32,768-token context and seven draft tokens. Each turn used a fresh request with its own history. The server could reuse matching prefixes. No time or turn cutoff was applied. The first ordinary lookup included a sentence before JSON. After two rejected turns we allowed a single unambiguous trailing lookup on either path and resumed from the saved response. The server later rejected an assisted read in Muse’s tool format. We recovered its JSON from the server log and continued with a plain response parser. Its 73 output tokens and 14.90 seconds come from server timing, with 1,907 input tokens reconstructed from slot length. The prior lookups were replayed without regenerating them. This is a supervised pilot with parser changes during execution.

The [attempts](../../results/rental.csv) include those turns and all repairs. Times cover coder calls and requested lookups, excluding loading, setup, grading and pauses for parser repairs. Some local grading overlapped generation. Cached input was 1,891 tokens ordinary and 20,519 assisted. The 151-token blueprint, its preparation and selector tokens are outside coder totals.

The initial 15 independent checks cover pricing, overflow, reconciliation and search. Five more cover member pricing. Separately, we froze [ten faults](../../results/rental-faults.csv) before generation. We changed one behavior per copy, checking the original five faults before and after maintenance. A project earns credit only when its own tests fail on the change and an independent test confirms the fault. See the [scoring tool](../../tools/fault_review.py). A missing witness or broken baseline invalidates that score.

The [fault table](../../results/rental-faults.csv) uses `p` for the rental and `club` for an exact `Club:` prefix. All probes except cancellation skip cancelled records. One means a project test failed, zero means none failed. Both projects missed lowercase `club:` at 31 hours despite testing lowercase at six hours. A separate post-trial grid checked 25,536 combinations of branch, cancellation, duration and rate per library. Both matched a reference price table. This diagnostic is outside the headline score.

Both projects passed strict Clippy after repairs and automatic formatting. The assisted project also returned a clean blueprint preview. In an unblinded review, its named pricing constants and shared reconciliation service made the rules easier to trace. The ordinary implementation grouped references again and needed three dereferences for a comparison. Both maintenance responses included every previous test verbatim. Removing only that text from the saved answers reduced retokenized source by 939 tokens ordinary and 1,820 assisted. This is a diagnostic, not measured savings from a new model run.

### Targeted edit replay

On disposable rental copies we replaced the three mistaken test bodies individually, then applied the saved maintenance body and appended only four new tests. Formatting reproduced both final files byte-for-byte. The 46 project tests, 20 independent cases, additional price grid and strict Clippy passed. The blueprint preview was clean.

Using the same GGUF vocabulary without special tokens, the saved final answer shrank from 3,561 to 1,734 tokens including the new section markers. Original maintenance lookup text was 2,249 tokens. The combined rule and test outline was 393. The initial three build lookup results totaled 3,114 tokens joined by newlines. The module assignment and selected Rental, agreed and browse interfaces took 237. These comparisons exclude prompt wrappers, model reasoning and retries. A replay cannot establish that a model will request fewer files or succeed with the shorter input.

### Local decoding speed

[Two Rust prompts](../../results/muse-speed.csv) asked for tied product rankings and tests of a capped parking charge. We warmed up each configuration, then counted generated tokens divided by total decode seconds, excluding prompt processing. One pass per setting on a 32 GB M2 Max. Unsloth’s bundled llama.cpp ran `unsloth/Muse-Glimmer-1.5-30B-GGUF` at UD-Q4_K_XL with the matching [DFlash2 draft](https://dev.meta.ai/docs/muse-glimmer/spec-decode). At depths 3 and 7 the target accepted 768/1,014 and 890/1,512 proposals respectively. All three GGUF settings returned identical source on both prompts. Three ranking tests and nine parking tests passed against the generated ranking code and a reference parking rule respectively.

A separate smoke test used Desktop’s generic DFlash flag. The engine selected DFlash2 at depth seven and returned a correctly structured file lookup. This single call does not establish tool reliability.

The earlier LayerFit MLX 3-bit model averaged 17.6 tokens/s in a separate run. Different weights, templates and runtimes make this a deployment comparison. The GGUF-only comparison isolates the draft setting more closely. Hardware load varied and a release build overlapped part of the depth-three run. These rates cannot predict end-to-end speed on a larger project.

### Local settings for handler work

[Seventeen setups](../../results/muse-settings.csv) wrote the same harbour commands on the 32 GB M2 Max, one pass each. Each prompt is about 2,550 tokens and shares its first 1,800 with the others. The runs below wrote four commands. Reply lengths differ, so compare the writing rate as well as the total.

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

We put the commands from eight of these setups into the harbour app. All 237 tests passed each time. These are now our settings for Muse, with four coders sharing one 64k context.

```sh
llama-server -m Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf \
  -md dflash-Muse-Glimmer-1.5-30B-Q4_K_M.gguf \
  --spec-type draft-dflash2 --spec-draft-n-max 7 \
  -fa on --swa-full -b 2048 -ub 2048 -c 65536 -np 4 -kvu
```

## Courier build and maintenance

At `6e465e8` we ran one serial pair with the stock `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` coder, greedy decoding, low reasoning effort and seed 505. The brief fixed the Rust interfaces, credit function and test file location. Each path started in an empty directory, used only its own files and received full visible Cargo diagnostics. We saved submissions before rustfmt, then built, tested and ran strict Clippy. Neither path had a time, output, lookup or repair limit. Each maintained its own result in a fresh session. The change and independent checks stayed hidden during the build.

- **Ordinary** received a bare Cargo library, file listing, regex search and grouped reads. Two submissions failed compilation. The next failed its own punctuation search test and strict Clippy. The third repair passed all 15 independent build cases.
- **Indexed** received records, latest revision selection, agreement, snapshot search, a workflow and 35 tests from an architect-written blueprint. The initial submission passed all 15 cases and needed one Clippy repair. Muse used the generated agreement service directly. Its maintenance submission used the versioned editor for the credit body and replaced the test file. The lint repair resubmitted the policy file and corrected stale documentation.

[Attempts](../../results/courier.csv) include all coder turns. Input includes 3,103 reused tokens ordinary and 7,465 indexed. The 147-token blueprint and selector inputs are separate. Time includes inference and requested lookups, excluding loading, blueprint preparation, the automatic editor opening, grading and a setup failure before model loading. A local timing script shadowed a Python module. Renaming it allowed the harness to resume from the saved response. Training and model weights stayed unchanged.

Build time fell from 598 to 261 seconds. Maintenance rose from 180 to 212 seconds. The harness required an initial selector question per assisted phase. It returned the map for the build and deferred the maintenance question. Muse then requested a map and read the policy again despite having the function open. The SQLite cache was enabled. Ordinary used Rust 1.95.0, indexed pinned 1.100.1. Rechecking every submission on 1.100.1 reproduced all compilation, lint and test outcomes. Feedback during generation could still differ.

### What the courier checks establish

After the change both passed 15 original and seven new independent cases. The unassisted project passed nine local tests and the assisted one passed 44, including 35 generated tests. Both added four business tests. The reference passed all 22 external cases. It used the generated search, with separately authored expected results.

We specified [eight credit faults](../../results/courier-faults.csv) before inference and injected each separately into copies of the final projects. Each compiled and failed independent checks. Only project test failures count. The probes changed ordinary eligibility at 29 or 30 minutes, air eligibility at 10, air rate at 60, lowercase routing at 60 or later, void handling, rounding on 101 cents and the cap at 10,000 cents. We refined the wrappers against the reference to avoid triggering unrelated void cases. After scoring, we also tried general lowercase matching, removing the ordinary cap and always rounding ordinary credits down. Both suites detected all three broader faults.

An unblinded review found that the ordinary policy named its thresholds and widened once before multiplication. The assisted implementation split the fee into quotient and remainder, but avoided hand-written grouping and conflict logic. The trial required an export in managed `src/lib.rs`. Muse removed its guide while adding the export. A later `apply --preview` rejected that file. In a separate replay we generated a fresh project with `exports = ["credits"]`, restored the unchanged credit implementation and tests, reapplied the plan and added a second export. Preview showed no pending changes. The public contract and all 22 external tests passed. This tested regeneration from a clean start, without migrating the edited library root.

The original assisted tests checked a lowercase route at 10 minutes and the ordinary cap at exactly 5,000 cents and an extreme fee. The cap gap already existed before maintenance. Two reviewer tests added lowercase `air:north` at 10, 59, 60 and 61 minutes on a 1,000-cent fee (expected 0, 150, 150, 150 cents), and ordinary fees of 4,999, 5,000, 5,001 and 10,000 cents at 30 minutes (all 750 cents). The assisted suite then detected all eight known faults. This diagnostic used the answers and is excluded from the model score.

For each fault, [compare](../../tools/fault_review.py) runs the clean and changed projects separately with locked offline Cargo. Declare the test count per target and independent target paths in advance. Require a green baseline, identical named cases, complete unfiltered results and an independent failure. Only project test failures earn credit. Replaying the frozen cases reproduced 8/8 ordinary and 6/8 assisted. Report inherited and new coverage separately in future comparisons.

[Release timings](../../results/courier-runtime.csv) are microseconds on Rust 1.100.1 with one warm-up per path and 11 alternating pairs. We used 10,000 parcel IDs, 5,000 older rows and a conflicting row for every ID divisible by 31. Forty first-page searches requested 20 IDs each, equally split among route, recipient plus route, absent and common terms. Outputs matched. Median snapshot plus search took 90.902 ms ordinary and 8.003 ms indexed. Median credit reporting took 2.075 and 3.355 ms respectively. This workload was added after the trial began.

## Box office build and maintenance

At `88f4cd8` we compared two complete workflows on one Rust 2024 library. Both used the stock `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` coder, greedy decoding, seed 505 and low reasoning effort. Each started in its own empty directory. The brief fixed public interfaces and business rules. Only the standard library was allowed.

- **Ordinary** started with an empty Cargo library and file listing, regex search and grouped reads.
- **Indexed** started with an architect-written blueprint for booking and price records, latest revisions, agreement checks, search and two workflows. Flatcode generated these files and 37 tests. Each phase required an opening question to the [v6 selector](#training-the-navigation-assistant), then allowed direct lookups. Both questions returned the map. Both grouped reads succeeded with the SQLite cache enabled.

The architect's blueprint measured 297 tokens with the coder tokenizer. Authoring time was unmeasured. Setup took 0.17 seconds for Cargo and 2.60 seconds for Flatcode. The comparison combines scaffolding, tests, prompting and navigation. It cannot isolate the effect of the small model or SQLite.

### Scoring the submissions

We saved each submission, scored formatting before rustfmt and returned visible build, test and strict Clippy failures for repair. No time, turn or output limit applied to these runs. Earlier capped attempts were discarded before restarting both paths. After the visible checks passed, each coder session started fresh on its own repository with the sponsor change. Neither saw the independent checks or the other repository.

| Stage | Ordinary | Indexed |
| --- | --- | --- |
| First build | 25/27 independent checks, strict Clippy failed | Failed to compile, independent checks unrun |
| Repaired build | 26/27 independent, 5/5 project tests | 26/27 independent, 44/44 project tests |
| First maintenance submission | 26/27 retained, 9/9 new, 8/8 project tests | 26/27 retained, 9/9 new, 50/50 project tests |

The reference passed 22 policy, five search and nine maintenance cases. Both submissions retained zero totals for supplied sections when nobody qualified for a refund. The reference omitted those sections. The wording allowed both readings. Both final projects passed strict Clippy after formatting.

[All attempts](../../results/box-office.csv) count coder input including reused prefixes (4,491 ordinary and 5,540 indexed) and all coder output. The blueprint and selector inputs are separate. Elapsed seconds include tools and inference, excluding loading and grading. Background repository checks overlapped some runs. Each phase took two lookups per path. The maintenance read returned 15,815 bytes ordinary and 50,969 indexed.

The initial assisted submission used 3,480 output tokens versus 5,779 ordinary. The initial assisted build and two later repairs failed on Rust iterator types. The first repair compiled and its own test exposed refund overflow. The ordinary build had the same overflow and passed its own tests. Muse corrected it while addressing Clippy feedback. Each fix required resubmitting whole changed files. After repairs the builds cost 9,348 versus 9,051 output tokens, and maintenance used 3,774 versus 4,021.

**Repair replay.** In a copy of the initial assisted build, a reviewer used the function editor to keep borrowed bookings with `values().copied()` and check multiplication before rounding refunds. The two replacement bodies used 254 and 356 Muse tokenizer tokens. The same two corrected files used 993 and 1,227. This counts Rust source only. The copy passed strict Clippy, all 44 project tests and 26/27 independent checks. The ambiguous zero-total case remained. These reviewer edits do not measure model performance.

### Testing the tests

We [introduced faults](../../results/box-office-faults.csv) separately in disposable copies. Each compiled. The CSV names one failing project test per detection. We excluded independent checks from detection counts. Six preselected faults removed public outputs. Both suites caught all six before and after maintenance.

After reading the final submissions we tried eight business and eight search changes. The business detections came from Muse's tests. The indexed search detections came from generated tests. External checks confirmed that each change altered required behavior, including a supplemental repeated-word example. The review was unblinded. These targeted cases do not estimate real-world defect rates.

**Follow-up replay.** We added two tests to the search component. For “red red blue”, the record “blue blue” must beat “red”. For “red blue”, the record “red blue” must beat “red red red”. We regenerated the original blueprint and reran the same eight search faults against its supplied tests. All eight caused test failures. This measures coverage of known faults. No model ran again and the original scores stand.

### Timing the finished libraries

[Release measurements](../../results/box-office-runtime.csv) use microseconds. We alternated order for 11 measured runs after one warm-up each. Each workload used 10,000 current bookings, 5,000 older revisions, 100 sections and 10,000 prices. We requested the first 20 results for ten queries each of four kinds — one section, agent plus section, absent word and common word. Both libraries produced identical outputs on this workload.

| Median milliseconds | Ordinary | Indexed |
| --- | ---: | ---: |
| Prepare snapshot | 2.520 | 4.292 |
| 40 queries | 59.229 | 5.714 |
| Snapshot plus queries, paired per run | 61.790 | 10.098 |
| Seat allocation | 3.135 | 4.189 |
| Door list | 5.821 | 6.789 |
| Refund report | 4.324 | 7.950 |

## Warehouse change

We extended the [fulfillment project](../../examples/blueprints/fulfillment.toml) with existing per-order billing and packing reports. Stock Muse received the rules without file names. Quarantine an order when the newest events disagree on payment, cancellation or the set of prerequisites. Keep it visible in general search, block dependent shipments and bill only scheduled orders. Pool accepted fees by carrier within each wave before rounding and capping handling.

Each run used an identical copy with 45 Rust files under `src`, greedy decoding, a fresh context, up to 32 lookups and 16,000 characters per result. All allowed grouped reads. We scored the first submission without compiler feedback. The [run data](../../results/warehouse.csv) counts coder input including reused prefixes, output, elapsed time excluding loading and selector requests. Other checks overlapped some runs. Timing is approximate.

- Ordinary tools offered listing, regex search and file reads. Adding optional navigation changed the prompt, but Muse used only ordinary tools. That submission passed all 25 hidden cases and failed its own test. It confused an order eligible for search with one ready to schedule.
- After that bypass we required an opening request to the selector, then allowed direct index queries. We repeated that condition with the same task after changing the map and classifier together. This is a replay on a known task. It cannot separate their contributions.
- The original 64 tests passed on the starting project. The unchanged app failed 15 of 25 independent cases. A reference implementation passed all 89. A build failure leaves the hidden checks unrun. Separate diagnostic copies exposed one more regression. The first indexed version silently expanded release search from reference-only to customer names. We checked that separately from the original 25.
- To assess maintainability, review names, duplicated rules, coupling, Rust idioms and test clarity. Check that the tests fail if the review queue empties, conflicts reach packing, release search or scheduling, handling reverts to per-order billing or the handling cap disappears. The independent suite caught all six faults on the reference. Only new test failures count toward detection.
- Both compiling submissions expected a blocked dependent to disappear from release search. Its own latest status still qualified it for search. The schedule alone had to block it. In a separate copy of the revised submission, the reviewer corrected that expectation, checked reference-only search and added direct release, dispatch and fee checks. All 78 tests passed and the suite caught six of six faults. No reviewer changes count toward the model results.

### Training the navigation assistant

We retrained only the classifier on top of the frozen decision model. Training used 1,232 requests in v5, 1,304 in v6 and 1,376 in v7. The two additions covered broad project questions, symptom searches, tests and dependency direction. No snippet implementations were training inputs. The confidence threshold stayed at 0.80.

[The request log](../../results/selector.csv) scores the whole suggested command or handoff. The 48 earlier requests are regressions. The 36 labelled replay were fresh for v6 and informed v7. The final 30 were held out from both revisions. The warehouse question is an incident replay, scored separately.

| Requests | v5 | v6 | v7 |
| --- | ---: | ---: | ---: |
| Earlier 48 | 44 | 47 | 47 |
| First 36 | 29 | 33 | 35 |
| Final 30 | 22 | 26 | 26 |

We kept v6. The second retrain tied on the final 30 and lost a previously correct symptom lookup. The next iteration needs new requests to measure generalization. Keep earlier cases as regressions and record which tools the coder actually used.

## Freight feature comparison

We ran `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` locally on identical copies of the [fulfillment scaffold](../../examples/blueprints/fulfillment.toml). All copies already contained the same scheduler and quote agreement services. This measures navigation while extending an existing project. It cannot tell us whether generating the original project helped.

Each run started a fresh process with greedy decoding, its own working directory and a ten-lookup allowance. The model had to implement the shipping policy, a capped handling fee and an invoice grouped by carrier. We required at least two unit tests. We scored the first submitted code, without compiler or test feedback. Ordinary search asked to read the scheduler’s result type at the ten-lookup limit. We resumed the conversation in a fresh process and allowed two more reads, covering the scheduler and quote agreement. The measurements include the original turns and repeated input from the restart, with extra calls and time identified separately.

- Ordinary search offered file listing, ripgrep and file reads.
- Direct access offered read-only Flatcode navigation with one argument per request. The selector could group several file paths into one read. This difference in the trial harness limits what we can attribute to the selector.
- The optional assistant run exposed both the selector and direct navigation. Muse bypassed the selector on all ten lookups.
- We then ran a separate comparison requiring natural language requests to the selector first. Each deferral unlocked one direct lookup. This additional condition followed the observed bypass.

The selector used the locally retrained navigation classifier on `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit`. In the selector-first run, the two models were loaded together and used 13.34 GB of peak MLX memory. They shared no weights or context. Of five questions, three produced grouped reads and two needed clarification. Two further direct requests were rejected by the experiment’s routing rule.

The [measurements](../../results/freight.csv) count all coder tokens, including reused input prefixes and all generated tokens. Attempts include deferrals and rejected requests. Fresh input excludes prefix reuse. The selector’s input is separate. Times include tool calls and inference, excluding loading and grading. Each result applies to one run. Some grading of earlier submissions overlapped later runs on the Mac, so timing is approximate.

We checked 18 independent cases against a reference implementation. To measure the submitted tests, we introduced six faults individually in disposable copies. They allowed cancelled or unpaid orders, rounded down, raised the fee cap by one cent, dropped unpriced orders or erased carrier totals. We counted only failures in the model’s own tests. Formatting and strict Clippy were scored separately. All four submissions needed rustfmt and manually reimplemented integer ceiling division. The supplied empty binary entry point also triggered unused-code warnings in some runs.

## Bounded catalog choices

Use `flatcode-dev search --modules --json --limit 6 "DESCRIPTION"`. The first three positions retain the original ranking. For longer descriptions, later positions also consider words and character fragments in IDs, names, purposes and assumptions. The result is advisory. Export still uses its original resolver.

The optional [local selector](../../tools/module_choice.py) takes a trusted executable path, a request and a callback. It skips inference for a resolved pin or fewer than two eligible options. The callback receives the request and a map from `Choice` to a pin and purpose. Return an offered enum value, `Choice.NONE` or `Choice.CLARIFY`. Only the engine can return `selected`. The callback can add a `suggested` pin without reordering results or running code.

The [description trial](../../results/shortlist.csv) used the [24 saved prompts](../../tests/fixtures/description_lookup.tsv) once per configuration against the release CLI at baseline `b87a20b` and the new index. The earlier classifier from the 144-request trial scored the same candidate descriptions with full IDs or letter labels. A score below 0.80 deferred the choice. Treat these prompts as regressions in later rounds.

## Blind maintenance comparison

Give fresh agents identical copies of a generated app with an undisclosed defect, the same symptom and an independent business rule. Withhold the patch and scoring key. Compare ordinary search and file reads, direct project queries and, after training, queries selected by the small model. Alternate tasks with and without a known symbol.

Before any edits, score the cause, smallest safe fix, affected callers, unaffected behavior, relevant tests and missing independent cases. Record commands, returned bytes and available usage separately. A single file read can include several files. Fewer commands alone cannot establish a cost saving. For a repair trial, apply each proposed fix in isolation and check it against the same hidden business cases.

## Local repair trial

We used two copies of the [purchase order scaffold](../../examples/blueprints/orders.toml), each with a different defect. One policy accepted paid **or** active orders. A local fee calculation in the other copy discarded paid or cancelled rows before selecting current orders. Each defect failed three independent checks before the repair. We checked each first patch against both public callers, including cancellations, ties and fee saturation where applicable.

Each trial started with the same symptom and rule for that defect, fresh conversation history and a single replacement to submit. Ordinary search allowed file listing, ripgrep and file reads. The Flatcode arm used read-only project commands with the SQLite cache enabled. A local classifier could supply the first lookup. We counted that lookup but excluded classifier inference from coder timing and tokens. We alternated which arm went first, allowed seven inspections per attempt and returned up to 8,000 characters per lookup. Neither arm received test feedback.

The [repair measurements](../../results/repairs.csv) sum tokenizer counts for every coder turn, including repeated prompts and all generated tokens. Result bytes count each returned tool string once. Seconds include prompt processing and generation, excluding model loading, command execution and tests. The two arms produced byte-identical changes. A single run per condition cannot isolate timing noise or the classifier’s contribution.

The [navigation comparison](../../results/navigation.csv) scores exact arguments as well as tool selection and appropriate handoffs. Both classifiers used the same wrapper and 0.80 confidence threshold. The 48 requests were held out from fitting. The final two columns replay them after adjusting the wrapper based on errors. Treat them as regression cases from here on.

On the same 32 GB M2 Max we measured each model separately with a 400-token Rust prompt and 96 generated tokens. After one warm-up, median decode speed over three samples was 20.0 tokens/s for `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` and 20.7 for `mlx-community/Muse-Glimmer-1.5-30B-MLX-4bit`. Peak MLX memory was 12.42 GB and 15.90 GB respectively. Only LayerFit attempted these repairs.

For the purchase order project we alternated release CLI queries with and without the SQLite cache. After one warm-up, the median of 15 runs fell from 16.0 to 9.8 ms for policy context, 16.6 to 10.3 ms for an exact snippet and 19.8 to 14.0 ms for a symptom. All three outputs matched byte for byte. These timings include CLI startup.

### Earlier measurements

The [print shop](../../results/pressroom.csv), [Gemma E4B](../../results/gemma-e4b.csv), [Gemma 12B](../../results/gemma-12b.csv) and [decision model](../../results/decision-model.csv) trials used earlier interfaces or tasks. Use them to trace design decisions. Their scores do not measure the current tools.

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

Measure [evidence reuse](verification.md#registry-cicd-and-downstream-evidence-reuse) separately. Compare accepted registry evidence with imported reruns. Count the cost of producing evidence, duplication avoided by the consumer, deliberate imports and remaining project checks. Investigate a specialist, parallel work or automatic performance selection only against a measured problem.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Task rights | Start with original private fixtures. Public tasks require recorded source, revision, attribution and permission to redistribute inputs, fixtures and results. |
| Q2 · Cost | Separate setup from each run. Report input and output tokens including retries, machine time, provider charges and human minutes. Publish rates for any cost conversion. |
| Q3 · Sample size | No predictive minimum is established. Use the pilot for feasibility. Broader claims require held-out tasks across the categories above and unseen registry revisions. |
| Q4 · Inherited evidence | Count each distinct accepted registry obligation once. Report production cost, avoided work, deliberate reruns and later-stage effort separately. |
| Q5 · Hardware | Compare policies within one hardware and workload profile. Repeat on other targets to detect ranking changes. Limit conclusions to measured environments. |

## Related documents

- [Specialist](specialist.md)
- [Performance](performance.md)
- [Verification](verification.md)
- [Development lifecycle](development-lifecycle.md)

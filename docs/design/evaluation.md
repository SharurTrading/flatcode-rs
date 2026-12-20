# Evaluation

> Can a small model deliver Rust that an engineer would accept and confidently change?

The [Rust pilot](../scope.md#rust-mvp) tests feasibility. Hosted trials guide design. The local comparison below remains a separate experiment. [Performance](performance.md) covers runtime budgets for the software it produces.

Score correctness first. Save the caller at its first build and at the agreed cutoff. Run the same independent checks on both. Report first-pass behavior, first-pass success including lint and caller tests, repairs and final acceptance separately. A failed solution still costs tokens. Include failed attempts and repairs in the cost per accepted task. If none pass, report the spend and zero acceptances.

Count discovery, assembly, actual imports and accepted work separately. A model can find a worker and still handwrite the entire queue. Label source-token estimates separately from measured usage.

Use the agent’s final usage counters for each run. Report input, its cached portion and total output separately. Count reasoning once when it is already in output. Price each request at the model’s applicable API rates for uncached input, cached input, writes and output. Link the rate card and distinguish estimates from invoices. When usage is unavailable, mark it unknown. Source length measures code written.

For desktop work, inspect the running application at wide and compact sizes. Check contrast, clipping, missing glyphs, focus, selection and error recovery. Drive a real action while work is stalled. A passing widget test alone cannot establish usability.

## Design for the next maintainer

The [handoff trial](../proof-of-concept.md) tested this design for [#4](https://github.com/SharurTrading/flatcode-rs/issues/4) with a model reviewer in place of a human. The [earlier reference trial](https://github.com/SharurTrading/flatcode-rs/blob/d2c3ea7d743c6ef7b44910d30126fa91c850f41c/docs/proof-of-concept.md) separated business rules from algorithms well, but its caller tests missed faults. Keep the [file index](../../references/INDEX.md), ordinary Rust and Cargo. Hold catalog growth until we know what improves the finished project.

The agent should need only two things from Flatcode. An index entry says when to use a pattern and when to skip it. The linked Rust file states its assumptions, exposes one main operation or type and carries its helpers and tests. The application owns the folder layout, vocabulary, policy and public API. A developer should be able to change a business rule without learning Flatcode.

### 1. Design one example worth copying

Start with the receipt report as a **practice case**. Ask an experienced Rust reviewer to mark up the whole delivered tree. Keep a short before-and-after example beside the pattern, outside the code the agent copies.

- **Application.** Sketch the rule in business terms first. Two runners can agree on a receipt. Only the outcome and digest decide agreement at the latest revision. Keep `(receipt.passed, receipt.digest.as_str())` visible in the report. If the rule grows, extract it under a name the team uses.
- **Pattern.** Keep revision selection and conflict detection private. For example, `latest_consensus` groups positions at every revision even though the report only needs disagreement at the latest revision. Compare a smaller implementation against the same contract and checks before adopting it. Keep the original intact as a control.
- **Tests.** Show one small example where changing the runner preserves agreement, and another where changing only the digest creates a dispute. Name each test for the outcome. Keep one realistic end-to-end case. Preserve separate checks for ordering and empty results.

### 2. Give the agent one short instruction

> Sketch the business rules and names using the surrounding project. Look up a pattern only for the reusable part. If it fits, copy it privately with its tests. Keep the rule visible at the call site. Write a focused test that would fail if each rule were wrong. Run the project checks and read the diff as its next maintainer.

Try the instruction alone on practice cases before showing the agent the example. Only keep the example if it fixes a recurring mistake. Reuse is optional. A clear direct implementation can win.

### 3. Test a handoff on unseen work

Compare **Luna alone**, **Luna with the proposed library** and **a frontier model alone** on the same unfamiliar repository change. Use an existing project vocabulary and leave room to choose internal symbols and layout. Freeze the brief, independent checks, individual faults and a second request in advance. Keep the second request hidden until a fresh maintainer takes over each solution without the author's chat.

| What to check | Evidence to collect |
| --- | --- |
| Behavior | First and final checks, repairs, and which single-rule changes escape the tests. Check inherited tests, caller tests and independent acceptance separately. |
| Business language | A reader identifies the rule, its failure case and the names that express it. Distinguish supplied symbols from choices the model made. |
| Maintenance | A fresh maintainer changes the rule and its test. Record unrelated edits, helper changes, regressions and review fixes across the whole tree. |
| Engineer judgment | Hide model and method labels. Ask a human Rust engineer which version they would merge, what they would rewrite and why. Allow ties or rejection of all three. |

Apply the [existing criteria](#decide-what-to-change) first. Reject a quality win if the assisted solution loses fault coverage, requires a rewrite or fails the handoff. Compare spend across implementation, review and change only for work of comparable quality. Report human effort separately. A single successful handoff justifies replication on fresh tasks. It cannot establish frontier parity.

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

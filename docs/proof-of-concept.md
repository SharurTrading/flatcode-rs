# Can a small AI build more reliable apps with tested code?

**A local coding model fixed two bugs on its first try with either toolset.** With Flatcode it read 55% fewer input tokens and wrote exactly the same amount. In an earlier print shop trial, Flatcode helped Muse and Luna avoid failures. Sol passed every check either way.

## The idea

A print shop knows when a job is ready to ship. It shouldn’t have to reinvent scheduling every time it builds an app.

An architect writes a short plan called a blueprint. Flatcode turns it into ordinary Rust files with tests. A coding model fills in the shop’s own rules. The team owns the code and can run it without Flatcode.

```mermaid
flowchart LR
    A[Blueprint] --> C[Flatcode]
    B[Tested components] --> C
    C --> D[Rust files and tests]
    D --> E[Add business rules]
    E --> F[Check the finished app]
```

## Can a local model fix a bug from a customer report?

We gave `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` a symptom and the business rule. It had to find the code, name the two affected callers and submit a fix. We gave it no filenames or function names.

| Customer report | Ordinary search | Flatcode | First fix |
| --- | ---: | ---: | --- |
| Paid orders still ship after cancellation | 5 lookups | 2 lookups | Both passed 6/6 checks |
| Suppliers still pay fees after settling an order | 4 lookups | 4 lookups | Both passed 7/7 checks |

**The fixes were identical.** In the second case, filtering out paid orders too early made an old unpaid version reappear. Both runs picked the latest revision first, then checked whether it was paid. Each run named both requested callers.

Across both repairs the coder used **12,444 → 5,626 input tokens**, **1,133 → 1,133 output tokens** and **156 → 91 seconds** of generation and prompt processing. Each turn included earlier tool results. We ran each case once per method on a busy Mac. This shows a smaller reading workload on two tasks. It doesn’t establish better fixes or a general speedup. [See the runs](repairs.csv) and [how we tested](design/evaluation.md#local-repair-trial).

## Print shop with and without Flatcode

We asked each model to build the same app twice, then change how customers could search and get prices. We checked each version against the same 140 business cases and two unusually long job schedules.

| Model | Without Flatcode | With Flatcode | What changed |
| --- | ---: | ---: | --- |
| Muse Glimmer 1.5 30B | 136/142 | 142/142 | Correctly identified blocked jobs. |
| Luna | 140/142 | 142/142 | Finished both large schedules within the test limit. |
| Sol | 142/142 | 142/142 | Passed every check both ways. |

**One bug explains why this matters.** Three jobs depended on one missing job. Muse’s own scheduler reported three blockers. All 22 of its tests passed. With Flatcode, Muse called the generated scheduler and correctly identified just the missing job.

Each model generated less text and finished sooner with Flatcode. The hosted models also read more, so their estimated bills went up. We ran one comparison per model. [See the measurements](pressroom.csv).

## Fine-tuned Gemma 4 E4B for tool selection

We wanted the catalog to grow without retraining the model every time we add code. We [trained Gemma on 9,155 tool conversations](design/development-lifecycle.md#train-tool-selection) without including snippet implementations. We loaded two files into Unsloth Studio and ran one training pass in **about 58 minutes on a 32 GB M2 Max**. Gemma picked the right command on **191 of 204 requests**.

### Can the catalog grow without retraining?

We added five components after training. Gemma fetched **all five** by catalog name. With descriptions alone it found **none**.

## Can a smaller model help an architect navigate code?

We gave [mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit](https://huggingface.co/mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit) a narrower job. It could suggest a project lookup, choose from six supplied options or flag a request that needed clarification. Nothing ran automatically.

We compared two versions of our local tool on the same 144 new, synthetic requests. Both used the same base model. We shortened the lookup instructions and trained small classifiers on 3,056 examples, including variations of the same questions. We left snippet code out of training.

| Correct responses | Earlier tool | Revised tool |
| --- | ---: | ---: |
| Navigate a project | 61/72 | 63/72 |
| Pick a catalog entry | 12/24 | 15/24 |
| Choose an architecture | 17/24 | 14/24 |
| Choose a way to test code | 16/24 | 18/24 |
| **Total** | **106/144** | **110/144** |

**Wrong suggestions fell from seven to four.** Other misses included asking for clarification when the answer was available. A correct response required the exact command and arguments, the right option or the appropriate response to an unclear, unsupported or unmatched request. [Compare each answer](decision-model.csv).

The clearest gain was navigation. Wrong lookup suggestions fell from four to one and median response time after startup fell from 96 to 52 milliseconds. Design choices got worse. In one case the model chose to refresh a page before it expired when the app needed to show an expired page immediately and refresh it afterward. We’d keep the architect in charge of those decisions.

### Does retraining help with project lookups?

We retrained the small model’s navigation classifier on 1,232 examples in about a minute, leaving the base model unchanged. On [48 fresh requests](navigation.csv), correct answers rose from **39 to 42**. Both versions gave one wrong direction, following inputs when the user wanted callers.

We updated the tool to handle explicit snippet usage requests directly and ask for clarification if the suggested direction conflicts with the request. Replaying those same questions gave **44 correct, four deferrals and no wrong suggestions** with the new classifier. That replay helped debug the tool. It was no longer a blind test.

In the repair trial the classifier suggested the first lookup for the supplier issue and deferred on shipping. Muse chose the remaining lookups. We haven’t isolated how much the classifier itself helped.

### Can it pick the right snippet from a description?

We tried [24 new requests](shortlist.csv) against 1,233 Rust modules. For example, one asked for a way to tell how far behind a subscriber was and whether it could still catch up. The old search missed `storage.stream_lag`. The new search put it fifth.

**The intended snippet appeared in the first six results 19 times, up from 13.** Seven answers entered the list and one dropped out. The first three places stayed unchanged. Each question had one intended ID, so another useful answer could count as a miss.

We let the same local model choose from those six or decline. With names and descriptions it got **15 right, one wrong and deferred eight**. With only letters and descriptions it got 15 right, two wrong and deferred seven. We kept the names visible and limited replies to the choices on offer. A suggestion never installs code.

There’s a cost to rebuilding the index. Median time for a fresh command rose from 23 to 192 ms. Reusing the loaded Rust catalog took about 2 ms per lookup, excluding startup and model time. On [59 familiar searches](../tests/fixtures/coverage.tsv) with known answers, the first result was already acceptable every time. We’d use that ranking directly.

## Stock and fine-tuned Gemma in the print shop

We tried Gemma 4 E4B and 12B before and after one pass through the same 9,155 tool conversations (V3). **Both tuned models picked the right command for all eight requests.** We scored these separately. For the Flatcode builds, we supplied the correct interfaces regardless of the tool score.

Each version tried to build the app one function at a time, once in plain Rust and once with Flatcode. **None of the eight builds compiled after two rounds of fixes.**

We then connected the services ourselves to see whether Gemma could decide which jobs could run and what to charge.

| Task | Stock E4B | Tuned E4B | Stock 12B | Tuned 12B |
| --- | ---: | ---: | ---: | ---: |
| Choose a tool | 5/8 | **8/8** | 4/8 | **8/8** |
| Original rules, first attempt | 65/67 | 10/67 | 16/67 | Didn’t compile |
| Original rules after feedback | 67/67 | 10/67 | 16/67 | 15/67 |
| Add a volume discount, first attempt | 21/73 | 14/73 | 22/73 | Didn’t compile |

**Pricing exposed the problem.** Tuned E4B charged only for full packs of 50. After feedback, both 12B versions still charged for jobs the shop couldn’t print. Tuned 12B also tried to call Flatcode from inside the app when adding the discount. That code couldn’t compile, so the checks never ran.

One pricing mistake can affect many orders. With the services connected, replacing only the pricing function with a known-good version made all 73 checks pass for both 12B versions. This was a separate diagnostic and doesn’t count toward either score.

We ran each setup once. Compare stock and tuned within each size because the output limits differed. See the [E4B measurements](gemma-e4b.csv) and [12B measurements](gemma-12b.csv).

## Repair shop

Fine-tuned Gemma E4B handled all four lookups, but returned commands when asked for Rust. Given those lookups, the original Gemma E4B and 12B models each needed two corrections to get three functions right. Muse passed on its first try. All three used Flatcode.

## Finding bugs in existing apps

Two apps each passed all 44 tests. One allowed empty film reels to be exported. The other admitted passengers to a full coach. Some tests asked the faulty rule itself what the right answer should be. We added an independent test to each app. Both failed before the fixes and passed afterward.

In [blind investigations](design/evaluation.md#blind-maintenance-comparison), separate Sol agents found both bugs with ordinary search and with Flatcode. Both methods identified the affected code and missing tests. Flatcode returned less text but took more commands.

| Investigation | Ordinary search | Flatcode |
| --- | ---: | ---: |
| Empty reels | 4 commands, 22.1 kB | 9 commands, 18.5 kB |
| Full coach | 5 commands, 26.5 kB | 8 commands, 13.7 kB |

One investigation per method per app. We counted the reported commands and replayed them to measure output bytes. These figures measure neither model tokens nor cost. We added source-word search and caller excerpts after the first task, then grouped file reads after the second.

## What we’re investigating next

**Does a small model earn its place between the architect and the code?** We’ll compare the same Flatcode tools with and without the navigation classifier on fresh bugs involving several files. We’ll count first-try fixes, missed callers and requests for human help. When an exact lookup is enough, the tool can skip the model.

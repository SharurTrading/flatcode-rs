# Can a small AI build more reliable apps with tested code?

**Flatcode helped Muse and Luna avoid failures in a print shop app.** Sol passed every check either way. In a separate trial, fine-tuning Gemma 4 E4B helped it choose tools. Both versions of Gemma struggled to turn the pieces into a working app.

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

### Stock and fine-tuned Gemma in the print shop

We gave both versions of E4B the same work, one function at a time. Each tried plain Rust and Flatcode. **None of the four builds compiled after two repair rounds.** Both versions struggled with search. With Flatcode they called the generated search service incorrectly, even with the interface in the prompt.

We then supplied the connections between the Flatcode services ourselves. That let us test the models’ rules for which jobs could run and what to charge.

| Task | Stock E4B | Fine-tuned E4B |
| --- | ---: | ---: |
| Pick the right tool for eight print shop requests | 5/8 | **8/8** |
| Original rules, first attempt with connections supplied | **65/67** | 10/67 |
| Same rules after compiler and lint feedback | **67/67** | 10/67 |
| Add volume pricing, first attempt with connections supplied | **21/73** | 14/73 |

The shop charges for every started pack of 50. Fine-tuned Gemma counted only full packs. When we added a discount after two packs, stock Gemma billed even a one-pack order for two. Replacing only the pricing function with a reference implementation passed all 73 checks. Both models passed the separate 12,000-job scheduling check at each stage using Flatcode’s scheduler.

This was one local trial per setup. We scored tool requests separately and gave both models the same correct interface information for the Flatcode builds. These checks measure business rules inside a working app. They don’t count as completed app builds. [E4B measurements](gemma-e4b.csv)

### Repair shop

Fine-tuned Gemma handled all four lookups, but returned commands when asked for Rust. Given those lookups, the original Gemma E4B and 12B models each needed two corrections to get three functions right. Muse passed on its first try. All three used Flatcode.

### Finding bugs in existing apps

Two apps each passed all 44 tests. One allowed empty film reels to be exported. The other admitted passengers to a full coach. Some tests asked the faulty rule itself what the right answer should be. We added an independent test to each app. Both failed before the fixes and passed afterward.

In [blind investigations](design/evaluation.md#blind-maintenance-comparison), separate Sol agents found both bugs with ordinary search and with Flatcode. Both methods identified the affected code and missing tests. Flatcode returned less text but took more commands.

| Investigation | Ordinary search | Flatcode |
| --- | ---: | ---: |
| Empty reels | 4 commands, 22.1 kB | 9 commands, 18.5 kB |
| Full coach | 5 commands, 26.5 kB | 8 commands, 13.7 kB |

One investigation per method per app. We counted the reported commands and replayed them to measure output bytes. These figures measure neither model tokens nor cost. We added source-word search and caller excerpts after the first task, then grouped file reads after the second.

## What we’re investigating next

Can a small model [trained on the new tools](design/development-lifecycle.md#train-tool-selection) save the architect several rounds of `grep`? We’ll check whether it finds the right files, callers and tests when a business rule changes.

Can we supply the connections automatically and let a small model focus on one business rule at a time? For Gemma 12B we’ll compare the original model and the tool-trained version on the same tasks. We’ll count successful builds, correct prices and repairs separately.

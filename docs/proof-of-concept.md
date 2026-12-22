# Can a small AI build more reliable apps with tested code?

**Flatcode helped two models avoid failures when we tested a print shop app.** A third model passed every check either way. We also taught a small AI on a Mac to fetch code it had never seen. It still needed help choosing the right piece.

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

We wanted the catalog to grow without having to teach the AI every new piece of code. We [trained Gemma to use the tools](design/development-lifecycle.md#train-tool-selection) with 9,155 examples containing no snippet implementations. We loaded the training and validation files into Unsloth Studio and ran one training pass. The run took **about 58 minutes on a 32 GB M2 Max**.

Gemma picked the right command on **191 of 204 requests**. This was a separate tool test. Gemma didn’t build the print shop apps above.

### Can the catalog grow without retraining?

We added five components after training. Gemma fetched **all five** when given their catalog names. With only a description of what each should do, it found **none**.

### Repair shop

Fine-tuned Gemma handled all four lookups, but returned commands when asked for Rust. Given those lookups, the original Gemma E4B and 12B models each needed two corrections to get three functions right. Muse passed on its first try. All three used Flatcode.

## What we’re investigating next

Can an architect give a small model enough information to choose the right parts and change an app safely? We’ll judge that by the mistakes independent tests catch, how often a person has to intervene, and whether another engineer can understand and change the result.

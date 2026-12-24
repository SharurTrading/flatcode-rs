# Making Flatcode easier for small models

> What we kept, dropped and built from the original plan, and the evidence behind each choice.

This page is for whoever plans the next change to generated command handlers. The first version proposed five steps from reading the freight example. The [grants trial](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#grants-trial) then showed which problems were real for local Muse.

## Decisions

| Original step | Decision | Why |
| --- | --- | --- |
| State the rule in the assignment | **Built**, one line per command | Our trial script had to scrape Muse’s rules out of TOML comments. |
| Describe each field and list the rows each command uses | Dropped | In grants, Muse’s one failed command confused two variables, not the meaning of a field. |
| Load and save rows in generated code | Dropped | Muse got eight of nine commands right first time with the current calls. |
| Check one handler from given rows | Deferred | Running the public examples as each command was finished gave enough feedback. |
| Declare facts that always hold | Now in the architect guide, as an ordinary test file | In the [hire shop](https://github.com/SharurTrading/flatcode-rs/blob/1300b94fcc03d2c9940036cd86251a7fe429ed79/docs/design/evaluation.md#hire-shop-trial), such a test caught seven of eight combination faults that the scenarios missed. |
| Retest after each step | **Kept** | It changed this plan. |

Five needs were missing from the original plan.

| Added | Problem it solves |
| --- | --- |
| **Scenario gaps**: `apply` and `verify` name commands never shown accepted or refused | Both grants apps missed the same four faults. The report names three of the commands involved. |
| **Distinct argument names**: `berth` arrives as `berth_id` | Muse named the loaded row after its argument. That caused its one failure in grants, then [seven of eight compile failures](docs/design/evaluation.md#what-the-coder-logs-show) in the first harbour run. |
| **Components in assignments**: `task` shows the checked helpers the architect chose, and `verify` names any left unmentioned | Muse wrote its own rounding because no assignment told it a tested version existed. |
| **`flatcode merge`**: combine a plan with only the new entries | Muse rewrote the whole blueprint to add one command. |
| **Folders, files and shared functions** in `[sections]` and `[helpers]` | One file per command left the same discount in two files, and `lib.rs` held 366 lines, nearly all generated. |

The [reference](docs/design/architecture-model.md#wire-commands-to-handlers) explains how to use them.

## Ideas to revisit only with evidence

- **Rows as handler parameters.** Ministral misused the row calls and failed most often on commands that change two rows. Reconsider this if a model we intend to use does the same.
- **Generating that test from the blueprint.** The hire shop’s was 390 lines, mostly sending requests and reading state back. Reconsider this once a second app needs the same code.
- **Checking one handler alone.** Reconsider this if repairs become the main cost.

## Known limits

- The gap report asks for one refusal per command. It cannot tell whether every condition was tested.
- Local models get expected replies wrong. Muse’s hire shop tests had 77 flagged, so the architect now writes the tests.

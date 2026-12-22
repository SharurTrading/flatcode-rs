# Does Flatcode help a local AI write better Rust?

> Direct Flatcode lookups took fewer requests. All three approaches produced equally correct results on the cases we tested.

An architect describes the app in a blueprint. Flatcode supplies Rust files and tests for reusable parts like scheduling. The coding model writes the business rules. The finished app runs without Flatcode.

## Adding a freight invoice

A carrier can quote a price for an order that never ships. We asked Muse Glimmer 30B (3-bit) to charge only for scheduled orders, flag disputed prices and calculate handling fees. It changed three files and wrote its own tests.

Every run started with the same [Rust project](../examples/blueprints/fulfillment.toml). We checked the first submitted code against 18 unseen cases, then introduced six faults to see which ones the model’s tests caught.

| How Muse explored the code | Requests | Checks passed | Faults caught | Coder output tokens |
| --- | ---: | ---: | ---: | ---: |
| Ordinary file search | 12 | 18/18 | 6/6 | 2,893 |
| Flatcode directly | 8 | 18/18 | 6/6 | 2,531 |
| Flatcode through a small model | 9 | 18/18 | 6/6 | 2,718 |

**The small model helped group file reads.** It retrieved six files in one call. Muse skipped it entirely when delegation was optional. We then required Muse to ask it first. That added coordination without improving the test results.

Each setup ran once. Ordinary search needed two extra requests after a restart. All submissions needed formatting, and Clippy flagged manual rounding in each. [See the measurements](freight.csv) and [test method](design/evaluation.md#freight-feature-comparison).

## Fixing two customer complaints

Paid orders shipped after cancellation. Suppliers still paid fees after settling an order. Given each symptom and its business rule, Muse produced identical fixes with ordinary search and with Flatcode. Both passed **13 of 13 checks** and identified all four affected callers.

Across [both repairs](repairs.csv), Flatcode reduced the coder’s input from 12,444 to 5,626 tokens. Output stayed at 1,133 tokens.

## How we got here

We trained Gemma 4 E4B to use tools in about 58 minutes on a 32 GB M2 Max. It fetched five new components by name, missed all five by description and struggled with business rules. Those [early trials](design/evaluation.md#earlier-measurements) led us to separate navigation from coding.

## What we’ll try next

Give Muse the same ability to request several files at once. If it still needs help choosing tools, try an adapter that switches on for navigation and off for coding. Check that Muse can still solve unfamiliar Rust tasks before adopting it.

# Does Flatcode help a local AI write better Rust?

> Muse Glimmer 30B needed the fewest lookups when it used Flatcode directly. Adding Jev-Style 0.8B for navigation let Muse read several files at once. All three approaches passed the same checks.

An architect describes the app in a blueprint. Flatcode supplies Rust files and tests for reusable parts like scheduling. The coding model writes the business rules. The finished app runs without Flatcode.

## The two local models

- **Coder** — `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` wrote the Rust and tests. We kept its weights unchanged.
- **Navigation assistant** — `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` chose which Flatcode lookup to suggest. We trained its classifier on 1,232 requests without including snippet code.

Both ran together on a 32 GB M2 Max. Peak MLX memory was **13.34 GB**.

## Adding a freight invoice

A carrier can quote a price for an order that never ships. We asked Muse Glimmer 30B (3-bit) to charge only for scheduled orders, flag disputed prices and calculate handling fees. It changed three files and wrote its own tests.

Every run started with the same [Rust project](../examples/blueprints/fulfillment.toml). We checked the first submitted code against 18 unseen cases, then introduced six faults to see which ones the model’s tests caught.

| How Muse explored the code | Requests | Checks passed | Faults caught | Coder output tokens |
| --- | ---: | ---: | ---: | ---: |
| Ordinary file search | 12 | 18/18 | 6/6 | 2,893 |
| Flatcode directly | 8 | 18/18 | 6/6 | 2,531 |
| Flatcode with the navigation assistant | 9 | 18/18 | 6/6 | 2,718 |

Muse skipped the assistant when delegation was optional. When we required Muse to ask it first, the assistant suggested three grouped reads and asked for clarification twice. One read retrieved six files. The direct interface in this trial allowed one file per request.

Each setup ran once. The 12 ordinary search requests include two after a restart. All submissions needed formatting, and Clippy flagged manual rounding in each. [See the measurements](freight.csv) and [test method](design/evaluation.md#freight-feature-comparison).

## Fixing two customer complaints

Paid orders shipped after cancellation. Suppliers still paid fees after settling an order. Given each symptom and its business rule, Muse produced identical fixes with ordinary search and with Flatcode. Both passed **13 of 13 checks** and identified all four affected callers.

Across [both repairs](repairs.csv), Flatcode reduced the coder’s input from 12,444 to 5,626 tokens. Output stayed at 1,133 tokens.

## What we’ll try next

Give Muse the same ability to request several files at once. If it still needs help choosing tools, try an adapter that switches on for navigation and off for coding. Check that Muse can still solve unfamiliar Rust tasks before adopting it.

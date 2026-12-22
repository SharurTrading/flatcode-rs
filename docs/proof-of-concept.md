# Can a local AI find and change the right Rust code?

> On two bug fixes, Muse read 55% fewer input tokens with Flatcode’s project index and made the same fixes as with ordinary search. On a new feature, giving Muse a navigation assistant didn’t improve correctness.

An architect describes the app in a blueprint. Flatcode supplies Rust files and tests for reusable parts like scheduling. The coding model writes the business rules. The finished app runs without Flatcode.

## The two local models

- **Coder** — `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` wrote the Rust and tests. We kept its weights unchanged.
- **Navigation assistant** — `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` chose which Flatcode lookup to suggest. We trained its classifier on 1,232 requests without including snippet code.

Both ran together on a 32 GB M2 Max. Peak MLX memory was **13.34 GB**.

## Can the index save repeated grep searches?

Flatcode links the blueprint to the current Rust files. Ask [where a snippet is used](design/architecture-model.md#navigate-a-generated-project) and the index gives file paths and line ranges for recorded uses. It flags possible matches in handwritten code separately. If all you have is a customer complaint, search by its keywords.

**“Cancelled orders are still shipping.”** With ordinary search, Muse listed files, ran `grep` and opened three files. With Flatcode it used two lookups. `flatcode map` showed the project structure. `flatcode context ready_to_ship` brought back the rule, its implementation, likely callers and related tests.

**“Suppliers still pay fees after settling an order.”** Muse searched for the symptom and traced it to handwritten billing code. Both approaches took four lookups.

Across [both repairs](repairs.csv), Muse made identical fixes, passed **13/13 checks** and found all four affected callers with either approach. The indexed workflow reduced coder input from 12,444 to 5,626 tokens. Output stayed at 1,133 tokens.

### What SQLite changed

In the indexed runs, Flatcode used an optional SQLite database per checkout to reuse names, signatures and call locations from unchanged files. Flatcode checks the current source on every lookup and can rebuild the index without the database.

We [timed the same queries with and without SQLite](design/evaluation.md#local-repair-trial). All three returned identical answers. Finding an exact snippet took 10.3 ms with the cache and 16.6 ms without it (median of 15 runs). This measures lookup speed separately from the coder’s token savings.

## Adding a freight invoice

Does a small model choosing lookups help Muse implement a new feature?

A carrier can quote a price for an order that never ships. We asked Muse Glimmer 30B (3-bit) to charge only for scheduled orders, flag disputed prices and calculate handling fees. It changed three files and wrote its own tests.

Every run started with the same [Rust project](../examples/blueprints/fulfillment.toml). We checked the first submitted code against 18 unseen cases, then introduced six faults to see which ones the model’s tests caught.

| How Muse explored the code | Requests | Checks passed | Faults caught | Coder output tokens |
| --- | ---: | ---: | ---: | ---: |
| Ordinary file search | 12 | 18/18 | 6/6 | 2,893 |
| Flatcode directly | 8 | 18/18 | 6/6 | 2,531 |
| Flatcode with the navigation assistant | 9 | 18/18 | 6/6 | 2,718 |

Muse skipped the assistant when delegation was optional. When we required Muse to ask it first, the assistant suggested three grouped reads and asked for clarification twice. One read retrieved six files. The direct interface in this trial allowed one file per request.

Each setup ran once. The 12 ordinary search requests include two after a restart. All submissions needed formatting, and Clippy flagged manual rounding in each. [See the measurements](freight.csv) and [test method](design/evaluation.md#freight-feature-comparison).

## What we’ll try next

Give Muse the same ability to request several files at once, then compare direct and assisted lookups on unfamiliar code. Count missed callers and incorrect fixes alongside requests. If Muse still needs help choosing tools, try an adapter that switches on for navigation and off for coding. Check that Muse can still solve unfamiliar Rust tasks before adopting it.

# Can a local AI find and change the right Rust code?

> Flatcode helped a local coder find its way around a Rust app. On a warehouse change, the revised tools cut lookups from ten to three. The code passed the business checks, but its own tests missed four of six faults.

An architect describes the app in a blueprint. Flatcode supplies Rust files and tests for reusable parts like scheduling. The coding model writes the business rules. The finished app runs without Flatcode.

## The two local models

- **Coder** — `netprojects/Muse-Glimmer-1.5-30B-LayerFit-MLX-3bit` wrote the Rust and tests. We kept its weights unchanged.
- **Navigation assistant** — `mlx-community/Jev-Style-0.8B-Decision-v3-mlx-8bit` chose which Flatcode lookup to suggest. We trained its current classifier on 1,304 tool requests without including snippet code.

Both ran together on a 32 GB M2 Max. Peak MLX memory was **13.52 GB** in the revised warehouse run.

## Can the index save repeated grep searches?

Flatcode links the blueprint to the current Rust files. Ask [where a snippet is used](design/architecture-model.md#navigate-a-generated-project) and the index gives file paths and line ranges for recorded uses. It flags possible matches in handwritten code separately. If all you have is a customer complaint, search by its keywords.

**“Cancelled orders are still shipping.”** With ordinary search, Muse listed files, ran `grep` and opened three files. With Flatcode it used two lookups. `flatcode map` showed the project structure. `flatcode context ready_to_ship` brought back the rule, its implementation, likely callers and related tests.

**“Suppliers still pay fees after settling an order.”** Muse searched for the symptom and traced it to handwritten billing code. Both approaches took four lookups.

Across [both repairs](repairs.csv), Muse made identical fixes, passed **13/13 checks** and found all four affected callers with either approach. The indexed workflow reduced coder input from 12,444 to 5,626 tokens. Output stayed at 1,133 tokens.

### What SQLite changed

In the indexed runs, Flatcode used an optional SQLite database per checkout to reuse names, signatures and call locations from unchanged files. Flatcode checks the current source on every lookup and can rebuild the index without the database.

We [timed the same queries with and without SQLite](design/evaluation.md#local-repair-trial). All three returned identical answers. Finding an exact snippet took 10.3 ms with the cache and 16.6 ms without it (median of 15 runs). This measures lookup speed separately from the coder’s token savings.

## Changing a warehouse app

Two updates to the same order can disagree. Customer service still needs to find it, but the warehouse must hold it and any shipments that depend on it. Muse had to find the affected files, update shipping and reporting, and charge handling once per carrier per dispatch wave.

Unlike the [earlier freight test](design/evaluation.md#freight-feature-comparison), every run could read several files at once. All started from the same generated project. We measured [first submissions](warehouse.csv) before repairs.

| How Muse navigated | Lookups | Hidden checks | Muse’s own new tests |
| --- | ---: | ---: | ---: |
| Ordinary file tools | 3 | Build failed | Unrun |
| Optional assistant, skipped by Muse | 3 | 25/25 | 8/9 |
| Original index and assistant | 10 | Build failed | Unrun |
| Revised index and assistant | 3 | 25/25 | 8/9 |

The old map omitted paths and Muse guessed wrong twice. We added paths and [retrained the navigation assistant](design/evaluation.md#training-the-navigation-assistant). On replay, the assistant chose the map immediately and both grouped reads succeeded.

**Did the code get better?** We saw no clear advantage over ordinary tools. Fixing one lifetime in a separate copy of the ordinary submission brought it to 25/25 too. Every submission needed formatting and failed strict Clippy. Both working submissions repeated the shipping rule in three places and wrote one incorrect test.

**Would the tests protect a future change?** Muse tested two 100-cent fees. Charging 3% once or twice gives the same answer. Two 1-cent fees reveal the mistake because each charge rounds up. The revised submission’s tests caught **2 of 6** injected faults. A reviewer’s [corrected tests](design/evaluation.md#warehouse-change) caught all six.

## What we’ll try next

Give both setups the same compiler feedback and a chance to fix their work on an unfamiliar task. Check whether the final code is easier to maintain and whether its tests catch realistic mistakes. Keep the original first attempts for comparison.

# Can small models combine reusable Rust components?

**On two new features, Flatcode didn’t improve first-build success or save tokens.** Both workflows passed every check on 2 of 8 first builds. Plain Rust finished 8 of 8 runs within budget. Flatcode finished 7 of 8. No agent combined two supplied components.

Hosted `gpt-6-luna` (max) and `gpt-6.1-terra` (medium) built two Rust features. **Relief** finds the cheapest routes from a depot and chooses deliveries under a fuel budget. **Meter** turns cumulative readings into usage periods and flags sustained spikes, accounting for resets and missing readings.

Each model tried each feature twice with plain Rust and twice with a Flatcode library. We reversed the starting order on the second pair. The [earlier trial](https://github.com/SharurTrading/flatcode-rs/blob/b5a7615ec0afb07986d46abf263635419d0e7b35/docs/proof-of-concept.md) used tasks that helped shape the examples. We froze the catalog, requirements and hidden tests before these 16 runs.

## How much passed without a repair?

| Model and workflow | Behavior on first build | All checks on first build | Accepted by cutoff | Faults caught by caller tests |
| --- | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 2/4 | 0/4 | 4/4 | 20/24 |
| Luna · Flatcode | 2/4 | 0/4 | 3/4 | 17/18 |
| Terra · plain Rust | 4/4 | 2/4 | 4/4 | 18/24 |
| Terra · Flatcode | 4/4 | 2/4 | 4/4 | 19/24 |

Each feature had 16 independent hidden tests, including exhaustive comparisons on small inputs. Full acceptance also required caller tests, formatting and strict Clippy. We independently checked each distinct revision in a clean build directory. Tests and Clippy counted separately toward a six-command limit. We scored the sixth snapshot on overruns and charged every retry. All eight libraries passed their own tests and replay.

After failed first builds, we counted 10 distinct revisions with plain Rust and 12 with Flatcode through the cutoff. Some changed code that had already passed. We injected six faults into each accepted submission. Independent tests caught all 90. The agents’ own tests caught 74.

In both Meter runs with [time buckets](../catalog/rust/data/measurements/series/time_buckets.rs), Luna initially mistook the bucket’s start time for a period number. With an origin of 100 and width of 10, a key of 110 means period 1. Luna’s tests caught the mix-up both times. In the first run, handwritten code had passed on command three. Switching to the component broke it. The fix passed on command seven, beyond the cutoff.

## What did the coding agents spend?

| Model and workflow | Caller lines | Uncached input | Cached input | Output | Est. USD | Per acceptance |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Luna · plain Rust | 466 | 64,132 | 643,285 | 45,126 | $0.035409 | $0.008852 |
| Luna · Flatcode | 443 | 74,121 | 1,128,465 | 62,950 | $0.050172 | $0.016724 |
| Terra · plain Rust | 344 | 15,067 | 244,635 | 6,545 | $0.060024 | $0.015006 |
| Terra · Flatcode | 375 | 17,993 | 267,241 | 7,179 | $0.067250 | $0.016813 |

With Flatcode, Luna used **39.5% more output tokens** and Terra used **9.7% more**. Reasoning accounted for 16,325 of Luna’s 17,824 extra output tokens. At estimated API rates, Luna with Flatcode cost about 11% more per accepted task than Terra with plain Rust.

Each row totals four runs, including failures and retries. Caller lines exclude tests, comments, blank lines and dependencies. Token counts come from agent usage counters. Input columns are disjoint. Output includes reasoning once.

[Standard API rates](https://developers.openai.com/api/docs/pricing) per million uncached input, cached input and output tokens were $0.10, $0.01 and $0.50 for Luna and $1, $0.05 and $5 for Terra. Every request used short context with zero cache writes. Estimates exclude task design, component selection, assembly, grading and review.

## Why the shape of a request matters

Luna’s first Relief pair passed the same 16 hidden tests. Plain Rust computed every distance in one search, then looked up each request.

```rust
    let distances = shortest_paths(roads, depot);
    let mut reachable = Vec::new();
    let mut unreachable = Vec::new();

    for (request_index, request) in requests.iter().enumerate() {
        match distances[request.site] {
            Some(cost) => reachable.push(ReachableRequest {
                request_index,
                cost,
            }),
            None => unreachable.push(request_index),
        }
    }
```

With Flatcode, Luna cached each destination but called [the single-route component](../catalog/rust/data/graphs/routing/weighted_route.rs) for each new site.

```rust
            if distances[request.site].is_none() {
                distances[request.site] = Some(
                    weighted_route(&adjacency, depot, request.site)
                        .expect("validated graph and endpoints")
                        .map(|route| route.total_cost),
                );
            }
```

The assisted implementation was shorter at 103 lines against 144. For 512 distinct destinations, elapsed time rose from **13.6 µs to 2.65 ms**. On the second pair Luna wrote its own search in both runs, taking 12.1 µs and 13.3 µs respectively.

These are medians of three rounds of 21 warmed calls per submission on an Apple M2 Max with Rust 1.100.1 in release mode. We checked the result first. All requests had unit impact and targeted the first 512 sites along a chain of 2,048 unit-cost roads from one depot with a fuel budget of 16.

## What the agents reused

The architect chose domains with known catalog coverage. Independent authors wrote the briefs, tests and six short programming queries. Four top results fit. The first routing result used signed costs, so the architect chose an unsigned alternative from the suggestions. The query for the earliest peak had no suitable match. A script wired the five selections into a two-component Relief library and a three-component Meter library. Agents could use any or none.

Only **3 of 8** assisted submissions called a supplied component at the cutoff. Luna used routing once and time buckets twice. Terra wrote both features itself each time.

The handoff needs to tell agents what each value means and when a component fits the workload. For these tasks that means distinguishing timestamps from period numbers and one destination from many. The results cover two hosted tasks. Local model performance remains unmeasured.

## What the earlier UI trial showed

In [Gallery](https://github.com/SharurTrading/flatcode-rs/blob/55a6675fd6775d82fcf355998af8ff8c824e2b10/docs/proof-of-concept.md), both agents built the editor themselves. The list component moved hidden records, too. The catalog now offers [moving a visible row while preserving hidden positions](../catalog/rust/data/records/ordering/move_visible.rs). These are the original Gallery captures.

| Luna with plain Rust | Luna with Flatcode |
| --- | --- |
| ![Plain exhibit inspector filtered to West](../.github/assets/gallery-plain.png) | ![Assisted exhibit inspector with the same filter and selection](../.github/assets/gallery-flatcode.png) |

# Verification

> How correctness and performance evidence is scoped, certified, cached and invalidated as software changes.

For the [first insertion](../scope.md#first-working-change), show which guarantee each check covers and why it is current or blocked. Use the same rule for individual functions and assembled applications.

## At a glance

```mermaid
flowchart TB
    Inputs["Execution snapshot and inputs"] --> Evidence["Scoped evidence receipts"]
    Evidence --> Gate{"Required evidence fresh and complete?"}
    Gate -->|Yes| Certified["Certified claim"]
    Gate -->|No| Blocked["Blocked claim"]
    Change["Relevant input or policy change"] --> Stale["Affected evidence stale"]
    Stale -.-> Gate
```

## Evidence and obligations

The snippet author declares each guarantee, its assumptions and executable checks. Every guarantee needs a required check. Every required check needs a guarantee. The deterministic engine executes the checks and derives certification under [Law 2](../../AGENTS.md#law-2--validation-travels-with-the-snippet-law-validation). Agents can contribute candidate evidence. Only independent acceptance can make it required.

| Stage | Question | Job runner example |
| --- | --- | --- |
| Registry | Does this version meet its contract? | Prove both quotient bounds under the positive divisor assumption. |
| Instantiation | Did the actual names, types and inputs bind correctly? | Compile the bound function and run its page example. |
| Composition | Do the pieces satisfy one another's assumptions? | Check that every path from the job list rejects zero before calling the function. |
| Project | Does the result solve the requested problem? | Independently check that the list reports two complete pages for 13 jobs at six per page. |

A passing check covers only its stated stage and scope. Repeat this reasoning for the worker. Local queue tests cannot establish the start time of a real job.

## Registry CI/CD and downstream evidence reuse

In the planned publication workflow, registry CI runs the deterministic engine in isolation and attests its inputs and outputs. It packages [scoped receipts](provenance.md#evidence-records) with the version. The project chooses a path per registry obligation.

| Path | Conditions | Result |
| --- | --- | --- |
| Trust a receipt | Verify the sealed package, external attestation and [producer authority](provenance.md#authority-and-protection). Match bindings, generated artifacts and all [execution inputs](#incremental-verification). | Reuse the recorded result at its original scope. |
| Import and rerun | Run the protected checks or workload through a trusted engine with a compatible profile. Changing protected sources requires an authorized new version or variant. | Keep a project-held receipt at the original registry stage. |
| Neither path qualifies | Report missing inputs, trust, coverage or capabilities. | The required obligation remains unresolved. |

Record the choice. Recompute certification under current project policy. Bounded results keep their bounds. Both paths leave instantiation, composition, application acceptance and target-hardware budgets to the project. [Qualified reference comparisons](performance.md#registry-benchmarks-and-reuse) apply only to the measured scope.

## Result states

| State | Meaning |
| --- | --- |
| Proven | The required formal proposition is established under its declared assumptions, within the stated proof scope |
| BoundedProven | A formal check establishes the proposition only within an explicit bound; the bound is part of the result |
| Passed | A required empirical check completed within its recorded coverage, such as tests, property checks, Loom exploration, Miri, fuzzing or a benchmark measurement |
| Failed | Evidence contradicts the requirement |
| Timeout | Validation did not complete within its budget |
| Unsupported | No available validator can establish the property |
| Errored | The tool or harness failed to produce a verdict |
| Pending | Required validation has not yet run |
| Stale | Relevant inputs changed and the prior result is no longer current |
| Blocked | An assumption, prerequisite or required measurement remains unresolved |

`Pending`, `Stale` and `Blocked` often describe an obligation's state rather than a tool's verdict. A single guarantee can have several required checks, and it is satisfied only when all required evidence is current and accepted.

A timeout, tool error, unsupported check, stale result, pending check or blocked assumption never satisfies an obligation. A timeout is not a pass, and passing tests never substitute for a required formal proof. A retry is a new run with its own recorded budget and result.

## Execution profiles and tool choice

Required evidence is protected; how it is executed is not always fixed. A snippet or component requirement declares the checks, test categories and any runner capabilities it needs. A project selects an execution profile that chooses the adapters, tools, versions, configuration and environment used to run those checks. A profile may be faster or more isolated than another; it may not omit a required check or weaken its acceptance criteria.

| Layer | Examples | Choice |
| --- | --- | --- |
| Test runner | Cargo test, nextest, a custom runner | Project profile, if it runs the required test binaries and categories |
| Test harness or check | Proptest, unit assertions, integration tests | Snippet or project specification; protected |
| Tool-specific evidence | Verus proof, Kani bounded proof, Loom model, Miri UB check | The requirement fixes the evidence class; not a runner setting |
| Benchmark framework | Criterion or Divan benchmark source | Snippet author, through declared variants and profiles |
| Measurement adapter | Linux perf counters, DHAT allocation tracing, a benchmark driver | Project profile, when the evidence profile matches |

Compare planned and executed cases, categories, seeds, filters, limits and retries. If the chosen runner omits doctests, run them separately or report the profile incomplete. A faster tool can replace a required evidence class only through the approved equivalence process in [Q6](#m1-decisions).

For Rust, start with Cargo tests, a separate doctest run and warning-free rustdoc. Run a required proof or schedule exploration with its own adapter. Missing tools leave those obligations unsupported. A quick development profile can guide repairs. Only the full protected profile can certify, and retries remain visible.

## Performance evidence

[Benchmark policy](performance.md#performance-requirements-and-policies) determines when a measurement is required. A budget applies to its workload, target and protected statistical rule. A missed budget fails. An inconclusive interval blocks the claim. A timing result cannot establish functional correctness.

## Incremental verification

Every result has explicit dependencies. Those include the content-addressed execution snapshot of source, generated and vendored inputs and dependency locks, specification and protected-policy hashes, snippet version, package input digest, sealed package pin for downstream runs and parameter bindings, test runner and execution profile, coverage and test filters, validator or benchmark version and configuration, feature flags and build settings, toolchain and dependency versions, target hardware and execution environment, benchmark profile and measurement settings, seeds and any upstream assumptions or contracts. A Git commit or tree ID is provenance for where a receipt was recorded, not a substitute for the materialized execution snapshot.

When an input changes, the engine follows those dependencies:

```text
function or specification changed
    → that function's evidence becomes stale
    → contracts and obligations that depend on it are rechecked
    → composition evidence that uses those contracts is rechecked
    → affected integration tests are scheduled
    → unrelated evidence remains current
```

The dependency graph is the source of both invalidation and retention. Verification is incremental because the engine knows what an evidence result actually depends on, not because it re-runs everything and compares timestamps. A change to a protected specification, documentation requirement, validator, benchmark, acceptance criterion or verification policy is not ordinary staleness: without an approval it blocks certification until the change is approved and revalidated.

## Caching and identity

Keep receipts, policies, acceptance decisions and required artifacts durable. The local index and execution cache are disposable. On a miss, verify an existing receipt against the current input manifest and trust context or rerun. A fresh checkout needs a verified attestation or trusted re-execution.

Receipts are append-only. Keep earlier failures and block conflicting results for the same inputs until policy resolves them. See [evidence records](provenance.md#evidence-records).

## Certification

Certification is a derived, current state of the obligation graph, not a stored approval flag. It is recomputed from the durable evidence set, current effective obligations, live input observations and policy; it is never written into a receipt or an index row. A required evidence set is certified only when every unmet condition is absent: required checks and performance budgets are fresh, the required assumptions are established, the result meets the required assurance, and any required producer attestation or acceptance is present. A fresh clone or cold index with missing durable evidence reports pending or unknown, never certified.

Partial evidence is reported honestly. Unsupported properties remain unsupported, unresolved assumptions remain blocked, and evidence from other guarantees is not counted toward them. If no available validator can establish a required property, the obligation is explicit; it is not converted into a weaker test and called complete.

## M1 decisions

| Question | Decision |
| --- | --- |
| Q1 · Proof dependencies | Track the whole compilation unit and transitive inputs until an adapter demonstrates complete finer dependencies. Widen invalidation when uncertain. |
| Q2 · Consumer choice | For each obligation record trust or rerun, pin, receipt digest, scope, producer, policy decision and outstanding stages. A missing required receipt stays pending. |
| Q3 · Uncertainty | Apply the [budget rule](performance.md#m1-decisions). Record an inconclusive measurement as `Blocked` with its interval and reason. Preserve distinct errors and timeouts. |
| Q4 · Environment | Record the [measurement inputs](performance.md#reproducibility-and-provenance), seeds, load and power controls. Only the protected profile may exclude demonstrated irrelevant variation. |
| Q5 · Runners | Adapters declare unit, integration, documentation and property suites plus isolation, timeout, filtering and seed support. Compare planned and executed cases. Missing coverage blocks certification. |
| Q6 · Equivalent tools | Require a protected mapping of proposition, assumptions, scope, coverage and assurance, approved by the snippet author or recorded human authority. Revalidate with the selected tool. |
| Q7 · Profiles | Give development and certification distinct IDs, cache keys and displayed status. A quick run is diagnostic only. Certification checks the complete protected profile. |
| Q8 · Waivers | A waiver never satisfies a missing check. A separately authorized, narrower claim needs its own obligations and fresh evidence. Keep the original unmet claim visible. |

## Related documents

- [Architecture model](architecture-model.md)
- [Provenance and storage](provenance.md)
- [Performance](performance.md)
- [Documentation and comments](documentation.md)
- [Snippets](snippets.md)
- [Development lifecycle](development-lifecycle.md)
- [Specialist](specialist.md)

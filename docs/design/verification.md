# Verification

> How correctness and performance evidence is scoped, certified, cached and invalidated as software changes.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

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

A snippet declares its guarantees, the assumptions under which they hold and the validation that establishes them. The engine turns those declarations, plus requirements attached to the architecture, into obligations. Evidence is recorded per guarantee and carries the scope under which it was obtained.

Validation runs at registry, instantiation, composition and project stages. An obligation from a higher stage is not satisfied by a local proof from a lower one. Published registry receipts ship in the locked package. Consumer reruns produce project-held receipts at the original stage. A receipt satisfies only an obligation at its stage and scope. A project may reuse a pinned registry receipt for a registry-stage obligation within its recorded scope, or import and rerun the required checks itself; see [registry CI/CD and downstream evidence reuse](#registry-cicd-and-downstream-evidence-reuse). The detailed rules for authoring, accepting and protecting evidence are in [Law 2](../../AGENTS.md).

The deterministic engine executes required validators and measurements and alone determines certification. Trusted CI is an execution environment for that engine, not a separate certifier: it attests the run, inputs and outputs. Agents may write candidate tests, proofs and benchmark programs; they do not write verdicts.

## Registry CI/CD and downstream evidence reuse

Registry CI/CD is shared validation infrastructure: registry-stage receipts for a pinned package, bindings, environment and profile can be reused across projects. For a published snippet package, registry CI/CD runs the required registry-stage checks and benchmarks under a recorded execution profile and environment, and the deterministic engine records the scoped receipts. The trusted registry CI attests the run, inputs and outputs. [Provenance and storage](provenance.md#evidence-records) defines receipt and attestation records; [authority and protection](provenance.md#authority-and-protection) defines trusted producers.

A consuming project has two supported paths for a pinned package. It may **trust the published evidence** for matching bindings, dependencies, toolchain, execution profile and environment, in which case the accepted registry-stage receipts serve as the required evidence for the snippet's registry-stage obligations and it does not rewrite or rerun those checks to duplicate the registry run. Or it may **import the validation and benchmark sources** it wants and run them itself under its own profile, recording its own evidence. The choice is per snippet or per obligation; neither path is forced. A project that imports owns the execution and evidence, but the imported tests and benchmarks remain protected snippet content: changing them is a new snippet version or variant, not caller configuration. A receipt records what the run produced, not a verdict, so trust does not inherit an approval: a trusted receipt qualifies as accepted evidence only when the registry's attestation is verified under the project's trust policy, and the engine recomputes certification from the project's current obligations and evidence.

Neither path discharges the other three stages. Registry-stage receipts do not discharge:

- instantiation obligations for the project's bindings, names, types, generated artifacts and filled implementation slots;
- composition obligations, including exposed preconditions, cross-component guarantees and slot-fill behavior;
- project-stage acceptance and application-specific validation; or
- target-hardware performance budgets and measurements.

A consuming project still establishes those obligations with its own required evidence, whether it trusts registry evidence or imports checks. "Do not duplicate the snippet's registry-stage checks and benchmarks" is not "no project tests": application acceptance tests, composition checks, project-stage budgets and target-environment measurements remain required where the project's guarantees and policy demand them. A project that selects a different profile, toolchain, environment or workload does not relabel the registry receipt; it establishes the required evidence under that scope, imports and runs the checks, or reports the obligation unresolved.

Trust and scope apply to every reuse:

| Condition | Requirement |
| --- | --- |
| Producer trust | The project's trust policy accepts the registry's attestation, or the required checks are re-executed by a trusted producer |
| Package identity | Verify the receipt’s input digest, bindings and generated artifacts against the [sealed package and external attestation](provenance.md#evidence-records) |
| Execution scope | Toolchain, runner or benchmark profile, dependencies, features, build settings, environment, hardware and measurement configuration are within the recorded scope; environment qualifications apply only to reference comparisons with all other inputs matched |
| Freshness | No relevant input has changed; a changed input makes the affected receipt stale rather than reusable |
| Modification | A locally edited package, validator, benchmark, workload or receipt is not registry evidence; protected-artifact and conformance findings apply |

Reuse never upgrades scope or result state: a bounded, sampled or model-checked result stays at that scope, and a benchmark measurement stays evidence only for its recorded workload, hardware, profile and environment, with any [qualified reference comparison](performance.md#registry-benchmarks-and-reuse) recorded separately. Reused evidence does not discharge target-hardware budgets. A project that imports the checks records its own execution and evidence; it does not inherit the registry receipt. [Performance](performance.md#registry-benchmarks-and-reuse) states the benchmark reuse and import rules, and [the execution profile rules](#execution-profiles-and-tool-choice) require a profile that actually runs every required check.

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

A test runner runs existing test binaries; swapping Cargo test for nextest does not require rewriting a standard Rust test. The snippet declares the categories and runner capabilities it needs, such as isolated processes or per-test timeouts; the engine checks that the selected runner covers them. A required category the runner does not execute, such as doctests when a profile excludes them, must be run by another capable adapter or the profile is incomplete. Requirements should name capabilities rather than a tool brand unless the tool's behavior is itself the guarantee.

Documentation examples that claim behavior are tests. The doctest category is part of the required test coverage; if the selected runner does not execute doctests, the engine runs that category separately or reports the profile as incomplete. Documentation requirements and rendering are specified in [documentation and comments](documentation.md).

Tool-specific evidence is not interchangeable with a runner. A Loom model check, a Miri execution or a Verus proof establishes a different proposition from a unit test run under nextest. Its requirement names the evidence class it needs; another tool can satisfy it only through accepted equivalence, not by being a faster runner.

Callers do not edit protected tests or validators to make a runner fit. The choices are to select another compatible profile, add a supported adapter, or publish a snippet version or variant that provides the required validation implementation. Application-specific acceptance tests may be added independently, but they do not replace the required evidence. Snippet authors should keep standard tests runner-neutral; where a test or benchmark needs framework-specific code, that code belongs to the package.

A project may use a quick development profile for iteration, but certification requires the required evidence at the required coverage. Retries, timeouts, filters and parallelism are part of the profile and the resulting evidence. A retried pass is not a clean first-attempt pass, and a timeout is not a pass; a requirement for deterministic behavior cannot be satisfied by retries. Changing a verification profile changes the evidence inputs, so the engine recomputes the affected evidence.

An illustrative shape:

```yaml
# Snippet requirement
validation:
  suites: [unit, integration]
  runner_capabilities: [isolated_processes, per_test_timeout]

# Project execution profile
execution_profile:
  runner: nextest
  retries: 0
  test_threads: 4
```

The execution profile changes; the test code does not.

## Performance evidence

A benchmark result is empirical evidence for a performance claim. It is scoped to the hardware and operating environment, benchmark profile, workload, parameter bindings, snippet version, toolchain and measurement configuration, and to the statistical decision rule used. It establishes the measured behavior under that profile; it does not establish correctness or architecture.

Performance budgets can be required for a component even when a snippet's benchmarks are optional. A required budget becomes an obligation; an informational benchmark is recorded without gating. The architect's budgets, profiles and workloads are protected specification. Implementation agents may propose optimizations or candidate benchmarks, but cannot weaken a requirement or reshape the workload to pass it.

A measurement that does not establish its required budget does not satisfy the obligation. Registry benchmark receipts are reusable across projects only within the environment, hardware, profile and workload they record; [Performance](performance.md#registry-benchmarks-and-reuse) states the reuse rules. [Performance](performance.md) defines the policies, adapters and reproducibility requirements. An inconclusive interval blocks the budget even when the point estimate looks favorable.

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

Evidence receipts are durable; the local execution cache and query index are disposable. Anything whose deletion could change a certification claim is durable: receipts, the required-evidence and acceptance policy, acceptance decisions and any policy-required artifact. The local cache stores execution memoization and derived views only. A cache miss re-runs validation or reuses a receipt whose manifest matches the current execution snapshot, policy and scope.

Evidence reuse is keyed by its semantic inputs, not by a path or time. A result is reusable only for the same execution snapshot, generated artifacts, specification, lock, bindings, validators or measurement tools, workload, coverage, settings, toolchain and environmental inputs. Content-addressed receipts make the connection between a result and what it certifies explicit. A receipt records what a run produced; it does not prove who produced it. Accepted evidence requires a trusted producer, meaning the deterministic engine, locally or in attested CI; reusing that evidence in a fresh environment requires a recorded attestation or re-execution. An unattested receipt is recorded, not certified. Registry-stage receipts reused by consuming projects follow the same producer, scope and attestation rules; see [registry CI/CD and downstream evidence reuse](#registry-cicd-and-downstream-evidence-reuse). [Provenance and storage](provenance.md#evidence-records) defines where receipts, policies and required artifacts live and how trust is recorded.

The engine can discard cache entries at any time; a cache miss re-runs validation when no durable receipt covers the current inputs, or reuses a matching receipt. A cached or reused result never upgrades its scope: if a result was bounded, sampled or model-checked, so is its reused form. Cache entries cannot change the acceptance policy or bypass a required check. Receipts are append-only; a newer pass does not erase an earlier failure, and competing results for current inputs leave the obligation uncertified until the policy resolves them.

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

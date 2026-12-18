# Verification

> How correctness and performance evidence is scoped, certified, cached and invalidated as software changes.

This is a proposed design; none of it is implemented yet. [AGENTS.md](../../AGENTS.md) is repository law, and [the main README](../../README.md) is the overview.

## Evidence and obligations

A snippet declares its guarantees, the assumptions under which they hold and the validation that establishes them. The engine turns those declarations, plus requirements attached to the architecture, into obligations. Evidence is recorded per guarantee and carries the scope under which it was obtained.

Validation runs at registry, instantiation, composition and project stages. An obligation from a higher stage is not satisfied by a local proof from a lower one. The detailed rules for authoring, accepting and protecting evidence are in [Law 2](../../AGENTS.md).

The deterministic engine executes required validators and measurements and alone determines certification. Agents may write candidate tests, proofs and benchmark programs; they do not write verdicts.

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
| Blocked | Required assumptions or prerequisite obligations remain unresolved |

`Pending`, `Stale` and `Blocked` often describe an obligation's state rather than a tool's verdict. A single guarantee can have several required checks, and it is satisfied only when all required evidence is current and accepted.

A timeout, tool error, unsupported check, stale result, pending check or blocked assumption never satisfies an obligation. A timeout is not a pass, and passing tests never substitute for a required formal proof. A retry is a new run with its own recorded budget and result.

## Performance evidence

A benchmark result is empirical evidence for a performance claim. It is scoped to the hardware and operating environment, benchmark profile, workload, parameter bindings, snippet version, toolchain and measurement configuration, and to the statistical decision rule used. It establishes the measured behavior under that profile; it does not establish correctness or architecture.

Performance budgets can be required for a component even when a snippet's benchmarks are optional. A required budget becomes an obligation; an informational benchmark is recorded without gating. The architect's budgets, profiles and workloads are protected specification. Implementation agents may propose optimizations or candidate benchmarks, but cannot weaken a requirement or reshape the workload to pass it.

A measurement that does not establish its required budget does not satisfy the obligation. [Performance](performance.md) defines the policies, adapters and reproducibility requirements. How the engine records statistically inconclusive results is an open question.

## Incremental verification

Every result has explicit dependencies. Those include the source and specification hashes, snippet version and parameter bindings, validator or benchmark version and configuration, toolchain and dependency versions, target hardware and execution environment, benchmark profile and measurement settings, seeds and any upstream assumptions or contracts.

When an input changes, the engine follows those dependencies:

```text
function or specification changed
    → that function's evidence becomes stale
    → contracts and obligations that depend on it are rechecked
    → composition evidence that uses those contracts is rechecked
    → affected integration tests are scheduled
    → unrelated evidence remains current
```

The dependency graph is the source of both invalidation and retention. Verification is incremental because the engine knows what an evidence result actually depends on, not because it re-runs everything and compares timestamps.

## Caching and identity

Cached evidence is keyed by its semantic inputs, not by a path or time. A result is reusable only for the same generated artifacts, specification, validator or measurement tool, workload, settings, toolchain and environmental inputs. Content-addressed receipts make the connection between a result and what it certifies explicit.

The engine can discard cache entries at any time; a cache miss re-runs validation. A cached result never upgrades its scope: if a result was bounded, sampled or model-checked, so is its reused form. Cache entries cannot change the acceptance policy or bypass a required check.

## Certification

Certification is a derived, current state of the obligation graph, not a stored approval flag. A required evidence set is certified only when every unmet condition is absent: required checks and performance budgets are fresh, the required assumptions are established and the result meets the required assurance.

Partial evidence is reported honestly. Unsupported properties remain unsupported, unresolved assumptions remain blocked, and evidence from other guarantees is not counted toward them. If no available validator can establish a required property, the obligation is explicit; it is not converted into a weaker test and called complete.

## Open questions

- How precisely can proof dependencies be extracted from Verus and other verifiers rather than approximated at crate or file level?
- How should evidence be shared between projects and registry versions without weakening trust in its provenance?
- How should benchmark uncertainty map to result states when a required budget is close to the measured value?
- Which environmental inputs must be recorded for benchmarks, and which are noise?
- When, if ever, should a recorded human waiver allow a claim to proceed while the unmet evidence stays visibly unmet?

## Related documents

- [Architecture model](architecture-model.md)
- [Performance](performance.md)
- [Snippets](snippets.md)
- [Development lifecycle](development-lifecycle.md)
- [Specialist](specialist.md)

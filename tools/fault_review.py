"""Score a paired Cargo mutation run in trusted disposable projects."""

from __future__ import annotations

import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

_TARGET = re.compile(r"^\s*Running (?:unittests )?(.+?) \(.+\)$")
_TEST = re.compile(r"^test (.+) \.\.\. (ok|FAILED)$")
_SUMMARY = re.compile(
    r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; "
    r"0 ignored; 0 measured; 0 filtered out;"
)


@dataclass(frozen=True)
class Detection:
    project: tuple[str, ...]
    witnesses: tuple[str, ...]


def _results(output: str, expected: dict[str, int]) -> dict[str, dict[str, str]]:
    """Require all named binaries and complete, unfiltered test summaries."""
    remaining = expected.copy()
    suites = {}
    target = None
    for line in output.splitlines():
        if header := _TARGET.match(line):
            target_name = header[1]
            if target is not None or target_name not in remaining:
                raise ValueError(f"unexpected or incomplete target {target_name}")
            target = target_name
            cases = {}
        elif target is not None:
            if test := _TEST.match(line):
                if test[1] in cases:
                    raise ValueError(f"duplicate test in {target}")
                cases[test[1]] = test[2]
            elif summary := _SUMMARY.match(line):
                failed = sum(status == "FAILED" for status in cases.values())
                if (
                    len(cases) != remaining.pop(target)
                    or failed != int(summary[3])
                    or len(cases) - failed != int(summary[2])
                    or bool(failed) != (summary[1] == "FAILED")
                ):
                    raise ValueError(f"test count mismatch in {target}")
                suites[target] = cases
                target = None
    if remaining or target is not None:
        raise ValueError(f"missing or incomplete targets: {sorted(remaining)}")
    return suites


def _run(root: Path, counts: dict[str, int], baseline: bool) -> dict[str, dict[str, str]]:
    run = subprocess.run(
        ["cargo", "test", "--locked", "--offline", "--lib", "--tests", "--no-fail-fast",
         "--color", "never", "--", "--format=pretty"],
        cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    if run.returncode != (0 if baseline else 101):
        raise ValueError(f"unexpected Cargo outcome ({run.returncode})\n{run.stdout[-800:]}")
    return _results(run.stdout, counts)


def compare(clean: Path, changed: Path, counts: dict[str, int], independent: set[str]) -> Detection:
    """The caller supplies the expected suite sizes and independent target paths."""
    if not independent or not independent < counts.keys() or any(counts[name] <= 0 for name in independent):
        raise ValueError("declare separate project and independent test targets")
    if not any(counts[name] for name in counts.keys() - independent):
        raise ValueError("no project tests")
    before = _run(clean, counts, baseline=True)
    after = _run(changed, counts, baseline=False)
    project, witnesses = [], []
    for target, cases in before.items():
        if any(status != "ok" for status in cases.values()):
            raise ValueError(f"failed baseline in {target}")
        if cases.keys() != after[target].keys():
            raise ValueError(f"test set changed in {target}")
        failures = witnesses if target in independent else project
        failures.extend(f"{target}::{name}" for name, status in after[target].items() if status == "FAILED")
    if not witnesses:
        raise ValueError("no independent witness for the fault")
    return Detection(tuple(sorted(project)), tuple(sorted(witnesses)))

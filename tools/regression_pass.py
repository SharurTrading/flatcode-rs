"""Specification-only regression pass for a trusted Rust application."""

from collections.abc import Callable
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

if __package__:
    from .cargo_repair import checked_proposal
    from .tool_guard import RegressionView, _rust_reply, inspect_tests
else:
    from cargo_repair import checked_proposal
    from tool_guard import RegressionView, _rust_reply, inspect_tests


def regression_prompt(specification: str, interface: str) -> str:
    """Only the approved behavior and calling convention belong in a fresh session."""
    if not specification.strip() or not interface.strip():
        raise ValueError("provide the specification and callable interface")
    return f"""Write application regression tests only. Derive expected values from the rules.
For each business rule cover normal behavior, an exception and a near miss.
Cross boundaries just below, at and beyond the limit. For ordered results,
use at least two distinct items on each side of a cutoff and assert their order.
Where relevant, distinguish arrival order from revision order. Follow the rules
for conflicts and filtering. Combine related cases into readable scenarios.
Assert exact externally observable results. If a rule is missing, ask for clarification.
Return only new, named Rust #[test] functions. No imports, helpers, ignored tests,
production changes or external I/O.

Available interface
{interface.strip()}

Specification
{specification.strip()}"""


def _format_tests(source: str, inline: bool) -> str:
    if not source.strip():
        raise ValueError("empty test proposal")
    prefix, suffix = "mod tests {\n", "\n}\n"
    with TemporaryDirectory() as directory:
        formatted = subprocess.run(
            ["rustfmt", "--edition", "2024", "--emit", "stdout", "--config", "skip_children=true"],
            input=prefix + source + suffix if inline else source,
            cwd=directory, check=True, capture_output=True, text=True,
        ).stdout
    if inline:
        if not formatted.startswith(prefix) or not formatted.endswith(suffix):
            raise ValueError("expected inline test functions")
        return formatted[len(prefix):-len(suffix)]
    return formatted


def _test_names(view: RegressionView) -> set[str]:
    return set(re.findall(r"^test (\S+)$", view.context, re.MULTILINE))


def _verify(view: RegressionView) -> tuple[str, ...]:
    current = inspect_tests(view.binary, view.root, view.path)
    added = _test_names(current) - _test_names(view)
    if not added:
        raise ValueError("no new tests found")
    parts = list(Path(view.path).with_suffix("").parts[1:])
    if parts == ["lib"] or parts == ["main"] or parts[-1] == "mod":
        parts.pop()
    if not view.path.endswith("/tests.rs"):
        parts.append("tests")
    expected = {"::".join([*parts, name]) for name in added}

    def cargo(*args: str) -> str:
        return subprocess.run(
            ["cargo", *args], cwd=view.root, check=True, capture_output=True, text=True,
        ).stdout

    cargo("fmt", "--all", "--check")
    cargo("clippy", "--locked", "--offline", "--all-targets", "--", "-D", "warnings")
    results = cargo("test", "--locked", "--offline", "--", "--format", "pretty")
    passed = set(re.findall(r"^test (\S+) \.\.\. ok$", results, re.MULTILINE))
    if missing := expected - passed:
        raise ValueError(f"new tests without passing results: {sorted(missing)}")
    return tuple(sorted(expected))


def run_regression_pass(
    binary: Path, root: Path, path: str, specification: str, interface: str, *,
    generate: Callable[[str], str], approve: Callable[[RegressionView, str], bool],
) -> tuple[str, ...]:
    """Use a fresh isolated generator and a separate trusted review callback.

    A failed preflight stops the write. Final checks run in the caller’s disposable copy.
    """
    prompt = regression_prompt(specification, interface)
    view = inspect_tests(binary, root, path)
    return _apply_tests(view, _rust_reply(generate(prompt)), approve)


def _apply_tests(view: RegressionView, source: str, approve: Callable[[RegressionView, str], bool]) -> tuple[str, ...]:
    path = view.path
    proposal = _format_tests(source, not path.endswith("/tests.rs"))
    if approve(view, proposal) is not True:
        raise PermissionError("test proposal not approved")
    checked = checked_proposal(view, path, proposal)
    if checked != proposal:
        proposal = _format_tests(checked, not path.endswith("/tests.rs"))
        if approve(view, proposal) is not True:
            raise PermissionError("repaired test proposal not approved")
    view.apply_approved(proposal)
    return _verify(view)

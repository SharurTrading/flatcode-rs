"""Run a single worker proposal in a trusted workspace. Only the caller grants approval."""

from __future__ import annotations

from collections.abc import Callable, Collection
from dataclasses import dataclass
import json
import re
import shlex
import subprocess
import sys
import tomllib
from pathlib import Path


@dataclass(frozen=True)
class FunctionView:
    """The caller keeps the target and version. Only send source to the coder."""

    binary: Path
    root: Path
    name: str
    version: str
    source: str

    def _context(self, change: str) -> str:
        tests = subprocess.run(
            [self.binary, "tests", self.name],
            cwd=self.root,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            check=True,
        )
        return f"{change.strip()}\n{self.source.rstrip()}\n{tests.stdout.rstrip()}\n"

    def regression_prompt(self, rule: str) -> str:
        """Ask separately for new project tests against the supplied business rule."""
        return (
            self._context(rule)
            + "Return only additional named regression tests. Derive expected results from "
            "the rule. Cross branches with thresholds, including near misses on either side. "
            "Use a realistic value beyond any cap. Check unchanged behavior too. "
            "Keep existing tests and production code intact."
        )

    def repair_prompt(self, change: str, *, diagnostic: str = "") -> str:
        """Skip discovery for a known target, including when retrying a lint failure."""
        return (
            self._context(change)
            + f"{diagnostic.strip()}\n"
            "Return only the new braced body. Keep the signature."
        )

    def apply_approved_body(self, body: str) -> subprocess.CompletedProcess[str]:
        """Called by the trusted integrator after reviewing this exact body."""
        return subprocess.run(
            [self.binary, "edit", self.name, self.version],
            cwd=self.root,
            input=body,
            capture_output=True,
            text=True,
            check=True,
        )


def inspect_function(binary: Path, root: Path, name: str) -> FunctionView:
    """Open one application function for a focused repair."""
    binary = binary.resolve(strict=True)
    root = root.resolve(strict=True)
    view = subprocess.run(
        [binary, "edit", name],
        cwd=root,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        check=True,
    )
    version, _, source = view.stdout.partition("\n")
    if not version or not source:
        raise ValueError("missing function version or source")
    return FunctionView(binary, root, name, version, source)


def _inspect(binary: Path, root: Path, *args: str) -> str:
    return subprocess.run(
        [binary, *args], cwd=root, stdin=subprocess.DEVNULL,
        capture_output=True, text=True, check=True,
    ).stdout.rstrip()


@dataclass(frozen=True)
class RegressionView:
    """Only the trusted caller selects the file, test name and exact approved text."""

    binary: Path
    root: Path
    path: str
    name: str | None
    version: str
    context: str

    def prompt(self, rule: str, *, diagnostic: str = "") -> str:
        request = (
            "Return only the corrected braced test body. Preserve the stated requirement. "
            "Use exact arithmetic for large expected values. If the implementation is wrong, "
            "report the mismatch instead of changing the test."
            if self.name else
            "Return only new #[test] functions. Reuse the listed helpers. "
            "Cross branches with thresholds and near misses. Derive expected values from the rule."
        )
        return f"{rule.strip()}\n{self.context}\n{diagnostic.strip()}\n{request}"

    def apply_approved(self, source: str) -> subprocess.CompletedProcess[str]:
        target = [self.name] if self.name else []
        return subprocess.run(
            [self.binary, "edit-tests", self.path, *target, "--apply", self.version],
            cwd=self.root, input=source, capture_output=True, text=True, check=True,
        )


def inspect_tests(binary: Path, root: Path, path: str, name: str | None = None) -> RegressionView:
    """Open an application test module for additions, or a single test for repair."""
    binary, root = binary.resolve(strict=True), root.resolve(strict=True)
    if name is not None and (not name.strip() or name.startswith("-")):
        raise ValueError("expected a test name")
    args = [name] if name else []
    view = _inspect(binary, root, "edit-tests", path, *args)
    version, _, context = view.partition("\n")
    if not version:
        raise ValueError("missing test version")
    return RegressionView(binary, root, path, name, version, context)


def inspect_failed_test(binary: Path, root: Path, path: str, output: str) -> RegressionView:
    """Focus one Cargo failure in an independently chosen application test file."""
    if not re.fullmatch(r"src/(?:[A-Za-z_]\w*/)*tests\.rs", path):
        raise ValueError("expected an application test module")
    module = path[4:-3].replace("/", "::")
    failures = re.findall(r"(?m)^---- (.+) stdout ----\r?$", output)
    if len(failures) != 1:
        raise ValueError("expected a single failing case")
    owner, _, case = failures[0].rpartition("::")
    if owner != module or not case.isidentifier():
        raise ValueError("failure does not belong to the chosen module")
    return inspect_tests(binary, root, path, case)


def _rust_reply(text: str) -> str:
    source = text.strip()
    if not source.startswith("```"):
        return source
    lines = source.splitlines()
    if (len(lines) < 3 or lines[0].strip() not in ("```", "```rust", "```rs")
            or lines[-1] != "```"):
        raise ValueError("expected one fenced Rust response")
    return "\n".join(lines[1:-1]).strip()


def _test_body(source: str, case: str) -> str:
    declaration = rf"#\s*\[\s*test\s*\]\s*fn\s+{re.escape(case)}\s*\(\s*\)\s*"
    body = re.sub("^" + declaration, "", source, count=1)
    if not body.startswith("{") or not body.endswith("}"):
        raise ValueError("expected the selected test or its body; review the mismatch")
    return body


def repair_failed_test(
    binary: Path,
    root: Path,
    path: str,
    rule: str,
    failure: subprocess.CompletedProcess[str],
    *,
    propose: Callable[[str], str],
    approve: Callable[[RegressionView, str], bool],
    recheck: Callable[[], subprocess.CompletedProcess[str]],
) -> subprocess.CompletedProcess[str]:
    """Try one repair to a confirmed faulty application test. Return the full recheck result.

    Only the proposal callback belongs to the worker. The integrator supplies the rule,
    reviews the exact replacement and reruns the original checks in the same workspace.
    """
    if failure.returncode != 101 or not rule.strip():
        raise ValueError("expected a failing Cargo test and an independent rule")
    output = failure.stdout or ""
    summaries = re.findall(r"(?m)^test result: FAILED\. \d+ passed; (\d+) failed;", output)
    if summaries != ["1"]:
        raise ValueError("expected one failed test in Cargo output")
    view = inspect_failed_test(binary, root, path, output)
    diagnostic = output.split(" stdout ----", 1)[1].split("\nfailures:", 1)[0].strip()
    if not view.name:
        raise ValueError("expected a single selected case")
    source = _rust_reply(propose(view.prompt(rule, diagnostic=diagnostic)))
    body = _test_body(source, view.name)
    if approve(view, body) is not True:
        raise PermissionError("test repair requires independent approval")
    # Keep any declaration so the Rust editor can verify it against the target.
    view.apply_approved(source)
    return recheck()


@dataclass(frozen=True)
class ChangeView:
    function: FunctionView
    tests: RegressionView

    def prompt(self, change: str) -> str:
        return (
            f"{change.strip()}\n{self.function.source}\n{self.tests.context}\n"
            "Return two sections. Under === body === give just the braced function body. "
            "Under === tests === give only new #[test] functions using the listed helpers. "
            "Check each branch at its boundaries and near misses. "
            "Read more only for a specific missing dependency."
        )


def split_change(answer: str) -> tuple[str, str]:
    """Separate proposed edits without authorizing or applying either one."""
    answer = _rust_reply(answer)
    sections = re.split(r"(?m)^[ \t]*===[ \t]*(body|tests)[ \t]*===[ \t]*\r?$", answer)
    if len(sections) != 5 or sections[0].strip() or sections[1::2] != ["body", "tests"]:
        raise ValueError("expected one body section followed by one tests section")
    body, tests = (_rust_reply(part) for part in sections[2::2])
    if not body.endswith("}") or not (body.startswith("{") or re.search(r"\bfn\s+\w+", body)) or not tests:
        raise ValueError("supply a body or matching function and new tests")
    return body, tests


def lookup_request(answer: str, *, readable: Collection[str] = ()) -> tuple[str, str]:
    """Accept a trailing lookup or an exact file from the caller’s source inventory."""
    path = answer.strip()
    if path and not isinstance(readable, str) and path in readable:
        return "read", path
    start = answer.find("{")
    if start < 0:
        raise ValueError("expected a lookup object")

    def unique_fields(pairs: list[tuple[str, str]]) -> dict[str, str]:
        fields = dict(pairs)
        if len(fields) != len(pairs):
            raise ValueError("duplicate lookup field")
        return fields

    payload = answer[start:].strip().removesuffix("```")
    request = json.loads(payload, object_pairs_hook=unique_fields)
    if not isinstance(request, dict) or request.keys() != {"tool", "arg"}:
        raise ValueError("expected only tool and arg")
    tool, arg = request["tool"], request["arg"]
    if tool not in ("read", "grep") or not isinstance(arg, str) or not arg.strip():
        raise ValueError("expected read or grep with a nonempty argument")
    return tool, arg


def inspect_change(binary: Path, root: Path, name: str, path: str) -> ChangeView:
    """Open both targets from one index snapshot. Approval remains per edit."""
    binary, root = binary.resolve(strict=True), root.resolve(strict=True)
    view = _inspect(binary, root, "edit", name, "--tests", path)
    versions, _, context = view.partition("\n")
    function_version, test_version = versions.split()
    source, marker, tests = context.rpartition(f"\nTests in {path}:")
    if not marker or not source:
        raise ValueError("missing maintenance context")
    return ChangeView(
        FunctionView(binary, root, name, function_version, source),
        RegressionView(binary, root, path, None, test_version, tests.strip()),
    )


def build_context(binary: Path, plan: Path, module: str, bindings: tuple[str, ...]) -> str:
    """Give a new module its assignment and selected blueprint interfaces up front."""
    binary, plan = binary.resolve(strict=True), plan.resolve(strict=True)

    def describe(action: str, name: str) -> str:
        return _inspect(binary, plan.parent, action, name, "--plan", str(plan))

    assignment = describe("task", f"module.{module}")
    blueprint = tomllib.loads(plan.read_text(encoding="utf-8"))
    project = blueprint["project"].replace("-", "_")
    services = {
        name for workflow in blueprint.get("workflows", {}).values()
        for name in workflow.get("steps", {})
    }
    local_path = re.compile(rf"(?m)^(use )?{re.escape(project)}::")
    interfaces = []
    for key in dict.fromkeys(bindings):
        interface = describe("show", f"service.{key}" if key in services else key)
        interfaces.append(local_path.sub(r"\1crate::", interface))
    records = [
        name for name in blueprint.get("records", {})
        if any(re.search(rf"\b{re.escape(name)}\b", line) for line in interfaces)
        and not any(f"use crate::domain::{name};" in line for line in interfaces)
    ]
    if records:
        interfaces.append("Generated records already exist. Import them in library modules:")
        interfaces.extend(f"use crate::domain::{name};" for name in records)
    policies = dict.fromkeys(
        policy for interface in interfaces
        for policy in re.findall(r"\| edit src/policies/([a-zA-Z_][a-zA-Z_0-9]*)\.rs\b", interface)
    )
    if any(re.search(r"BTreeMap<[^,]+, &", item) for item in interfaces):
        interfaces.append(
            "For maps of borrowed records, map.values().copied() yields &Record. "
            "Test helpers returning these maps must borrow the input slice (&[Record])."
        )
    return "\n".join([
        assignment, *interfaces,
        *(f"Public policy import: use crate::policies::{name};" for name in policies),
        f"In src/main.rs import the library with use {project}::{module}; "
        f"Do not redeclare mod {module}; or duplicate generated records. "
        "Call the selected services and components directly. "
        "For a separate tests.rs, declare #[cfg(test)] mod tests; once without #[path].",
    ])


def _local(root: Path, value: str) -> bool:
    path = Path(value)
    return (
        bool(value)
        and not value.startswith("-")
        and not path.is_absolute()
        and ".." not in path.parts
        and (root / path).resolve().is_relative_to(root)
    )


def _requires_approval(root: Path, args: tuple[str, ...]) -> bool:
    match args:
        case ("flatcode", "--version") | ("flatcode", "apply", "--help" | "--capabilities"):
            return False
        case ("flatcode", "map" | "issues" | "changes"):
            return False
        case ("flatcode", "read", *names) if names and all(
            name.strip() and not name.startswith("-") for name in names
        ):
            return False
        case (
            "flatcode", "find" | "impact" | "context" | "trace" | "tests" | "evidence" | "diagnose", name
        ) if name.strip() and not name.startswith("-"):
            return False
        case ("flatcode", "show" | "task", *options):
            plan = "blueprint.toml"
            if len(options) >= 2 and options[-2] == "--plan":
                plan = options.pop()
                options.pop()
            if _local(root, plan) and (
                not options or (len(options) == 1 and options[0] and not options[0].startswith("-"))
            ):
                return False
        case ("flatcode", "apply", plan, "--out", destination, *flags):
            if _local(root, plan) and _local(root, destination) and flags in ([], ["--preview"]):
                return not flags
        case ("flatcode", "get", query, *options) if query and not query.startswith("-"):
            if not options:
                return False
            if len(options) == 2 and options[0] == "--out" and _local(root, options[1]):
                return True
        case ("cargo", "test", "--locked") | ("cargo", "fmt", "--all", "--check"):
            return True
        case ("cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"):
            return True
    raise PermissionError("unsupported command or path outside the workspace")


def run_proposal(
    binary: Path,
    root: Path,
    proposal: str,
    *,
    approved: tuple[str, ...] | None = None,
) -> subprocess.CompletedProcess[str]:
    """Approval is an exact argument vector from the trusted caller, never from the worker."""
    if len(proposal.splitlines()) != 1 or "\0" in proposal:
        raise PermissionError("expected one command")
    try:
        args = tuple(shlex.split(proposal))
    except ValueError as error:
        raise PermissionError("invalid quoting") from error
    root = root.resolve(strict=True)
    if _requires_approval(root, args) and args != approved:
        raise PermissionError("writes and project checks need independent approval for this exact command")
    executable = binary.resolve(strict=True) if args[0] == "flatcode" else "cargo"
    return subprocess.run(
        [executable, *args[1:]],
        cwd=root,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        check=False,
    )


if __name__ == "__main__":
    binary = Path(__file__).resolve().parents[1] / "target/debug/flatcode"
    try:
        result = run_proposal(binary, Path.cwd(), sys.stdin.read())
    except PermissionError as error:
        sys.exit(f"Proposal rejected: {error}")
    sys.stdout.write(result.stdout)
    sys.stderr.write(result.stderr)
    sys.exit(result.returncode)

"""Wire an applied Rust workflow before delegating a new business function."""

from dataclasses import dataclass
from pathlib import Path
import re

if __package__:
    from .tool_guard import _inspect, inspect_function, inspect_tests, split_change
else:
    from tool_guard import _inspect, inspect_function, inspect_tests, split_change


@dataclass(frozen=True)
class WorkflowHandoff:
    handler: str
    starter: str
    public: str
    signature: str
    interface: str

    def apply_approved(self, binary: Path, root: Path, module: str, answer: str) -> None:
        """Stage the reviewed body and tests in a disposable copy with an untouched starter."""
        if not re.fullmatch(r"[a-z][a-z0-9_]*", module):
            raise ValueError("expected an exported module name")
        body, tests = split_change(answer)
        path = f"src/{module}.rs"
        function = inspect_function(binary, root, f"{module}::{self.handler}")
        if (root / path).read_text(encoding="utf-8") != self.starter:
            raise ValueError("expected an unchanged workflow starter")
        function.apply_approved_body(body)
        # An inline test edit is versioned against the entire file, including the new body.
        inspect_tests(binary, root, path).apply_approved(tests)

    def prompt(self, rule: str) -> str:
        """Expose the processed input to the worker. The public entry stays with the caller."""
        return f"""{rule.strip()}

Already wired
{self.interface}

Implement only this Rust 2024 function body
{self.signature}

Use result directly. The workflow has already processed the records.
Tests call the public entry below. Each call consumes its input vector.
Use fresh inputs per call. Derive expected amounts step by step from the
rules, rounding only as specified. The tests already import `super::*`.
{self.public}
Return exactly two sections, no prose or fences. No extra imports, unsafe,
I/O, ignored tests or lint suppression. Include named boundary and interaction tests.
=== body ===
{{ ... }}
=== tests ===
#[test] fn ..."""


def workflow_handoff(
    binary: Path,
    root: Path,
    workflow: str,
    *,
    entry: str,
    handler: str,
    output: str,
    parameters: dict[str, str] | None = None,
) -> WorkflowHandoff:
    """Return application-owned source for a new module. The architect owns Rust types."""
    binary, root = binary.resolve(strict=True), root.resolve(strict=True)
    parameters = parameters or {}
    names = [entry, handler, *parameters]
    if (
        len(set(names)) != len(names)
        or set(names) & {"result", "source", "records"}
        or any(not re.fullmatch(r"[a-z][a-z0-9_]*", name) for name in names)
    ):
        raise ValueError("expected distinct application names without binding collisions")
    if not re.fullmatch(r"[a-z][a-z0-9_]*", workflow):
        raise ValueError("expected a workflow name")
    details = _inspect(binary, root, "show", f"workflow.{workflow}")
    record = re.search(r"^records: Vec<(\w+)>$", details, re.MULTILINE)
    signature = re.search(
        rf"^src/workflows/{workflow}\.rs:\d+ fn {workflow}\(source: &impl crate::ports::(\w+)\)"
        r" -> (\w+(?:<'_>)?)$",
        details,
        re.MULTILINE,
    )
    if not record or not signature:
        raise ValueError("expected an applied workflow with a single record input")
    record = record[1]
    source, result = signature.groups()
    fields = _inspect(binary, root, "show", record)
    fields = next((line for line in fields.splitlines() if line.startswith(f"{record} {{")), None)
    steps = [line.strip() for line in details.splitlines() if line.strip().startswith("result.")]
    if not fields or not steps:
        raise ValueError("missing record fields or workflow results")
    if any("winners and disputed IDs" in step for step in steps):
        steps.append(
            "Winners already exclude disputed IDs. Iterate winners directly. "
            "Only conflicting rows at the SAME highest revision are disputed. "
            "Test that a newer revision replaces an older one separately."
        )
    extras = "".join(f", {name}: {kind}" for name, kind in parameters.items())
    args = "".join(f", {name}" for name in parameters)
    public = f"pub fn {entry}(records: Vec<{record}>{extras}) -> {output}"
    private = f"fn {handler}(result: crate::workflows::{result}{extras}) -> {output}"
    starter = f"""use crate::domain::{record};

{public} {{
    let source = crate::adapters::Memory{source} {{ records }};
    let result = crate::workflows::{workflow}(&source);
    {handler}(result{args})
}}

{private} {{
    todo!()
}}

#[cfg(test)]
mod tests {{
    use super::*;
}}
"""
    return WorkflowHandoff(handler, starter, public, private, "\n".join([fields, *steps]))

"""Wire an applied Rust workflow before delegating a new business function."""

from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re

if __package__:
    from .cargo_repair import checked_proposal
    from .tool_guard import _inspect, _rust_reply, inspect_function
else:
    from cargo_repair import checked_proposal
    from tool_guard import _inspect, _rust_reply, inspect_function


@dataclass(frozen=True)
class WorkflowHandoff:
    handler: str
    starter: str
    public: str
    fields: str
    signature: str
    interface: str
    schema: dict
    entry: str
    parameters: dict[str, str]
    output: str

    def apply_approved(self, binary: Path, root: Path, module: str, answer: str) -> None:
        """Stage the reviewed body in a disposable copy with an untouched starter."""
        if not re.fullmatch(r"[a-z][a-z0-9_]*", module):
            raise ValueError("expected an exported module name")
        body = _rust_reply(answer)
        if not body.startswith("{") or not body.endswith("}"):
            raise ValueError("expected only the braced handler body")
        path = f"src/{module}.rs"
        function = inspect_function(binary, root, f"{module}::{self.handler}")
        if (root / path).read_text(encoding="utf-8") != self.starter:
            raise ValueError("expected an unchanged workflow starter")
        function.apply_approved_body(checked_proposal(function, path, body))

    def test_interface(self) -> str:
        """The fresh test writer sees the public contract, never the handler or its output."""
        return f"""Inside an inline tests module use super:: for the function and record.
{self.public.replace("pub fn ", "super::", 1)}
super::{self.fields}
Each call takes ownership of its vector. Use fresh inputs per test and clone
repeated records explicitly. Calculate expected values independently and
assert exact literal results. No imports or helper functions."""

    def prompt(self, rule: str) -> str:
        """Expose the processed input to the worker. The public entry stays with the caller."""
        return f"""{rule.strip()}

Already wired
{self.interface}

Implement only this Rust 2024 function body
{self.signature}

Use result directly. The workflow has already processed the records.
Return only the braced body. A separate worker writes the tests.
No tests, extra functions, unsafe, I/O, lint suppression or prose.
Use idiomatic Rust and pass strict Clippy."""


def workflow_handoff(
    binary: Path,
    root: Path,
    workflow: str,
    *,
    plan: Path,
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
    schema = _schema(binary, root, workflow, plan)
    record, source = schema["record"], schema["source"]
    result = schema["result"] + ("<'_>" if schema["borrowed"] else "")
    members = ", ".join(f"{key}: {kind}" for key, kind in schema["fields"].items())
    fields = f"{record} {{ {members} }}"
    outputs = schema["outputs"]
    if not members or not outputs:
        raise ValueError("missing record fields or workflow results")
    steps = [f"result.{item['name']} {item['description']}" for item in outputs]
    steps.append(f"{record} is already imported from crate::domain.")
    if any(item["borrowed_map"] for item in outputs):
        steps.append(f"For borrowed maps, values().copied() yields &{record}.")
    if any(item["consensus"] for item in outputs):
        steps.append(
            "Winners already exclude disputed IDs. Iterate winners directly. "
            "Only conflicting rows at the SAME highest revision are disputed. "
            "A newer revision replaces an older one."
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
mod tests {{}}
"""
    return WorkflowHandoff(
        handler,
        starter,
        public,
        fields,
        private,
        "\n".join([fields, *steps]),
        schema,
        entry,
        dict(parameters),
        output,
    )


def _schema(binary: Path, root: Path, workflow: str, plan: Path) -> dict:
    # Only the trusted plan supplies types and reference rules. Check its bindings against the checkout.
    schema = json.loads(
        _inspect(binary, root, "show", f"handoff.{workflow}", "--plan", str(plan.resolve(strict=True)))
    )
    outline = json.loads((root / ".flatcode.json").read_text(encoding="utf-8"))["outline"]
    bindings = schema["bindings"]
    actual = {
        item["name"]: hashlib.sha256(item["detail"].encode()).hexdigest()
        for item in outline["files"].values()
        if item["name"] in bindings
    }
    if outline["project"] != schema["project"] or bindings != actual:
        raise ValueError("workflow or record differs from the applied blueprint")
    return schema

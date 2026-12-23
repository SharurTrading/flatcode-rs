"""Render data-only scenarios as reviewed Rust tests using an independent reference."""

from collections.abc import Callable
from dataclasses import dataclass
import json
from pathlib import Path
import re

if __package__:
    from .regression_pass import _apply_tests, inspect_tests, RegressionView
    from .grouped_rates import grouped_reference
    from .workflow_handoff import WorkflowHandoff
else:
    from regression_pass import _apply_tests, inspect_tests, RegressionView
    from grouped_rates import grouped_reference
    from workflow_handoff import WorkflowHandoff


@dataclass(frozen=True)
class ScenarioPlan:
    entry: str
    record: str
    fields: tuple[str, ...]
    arguments: tuple[str, ...]
    output: str

    @classmethod
    def from_step(cls, step: WorkflowHandoff) -> "ScenarioPlan":
        fields = step.schema["fields"]
        if any(t != "u64" for t in (*fields.values(), *step.parameters.values())):
            raise ValueError("expected u64 fields and arguments")
        output = step.output.replace(" ", "")
        if output not in {"u64", "bool", "Vec<u64>", "Vec<(u64,u64)>"}:
            raise ValueError("unsupported scenario interface, use reviewed Rust tests instead")
        return cls(step.entry, step.schema["record"], tuple(fields), tuple(step.parameters), output)

    def prompt(self, rule: str) -> str:
        if not rule.strip():
            raise ValueError("provide the approved rules")
        shape = ", ".join(['"scenario_name"', "rows", *self.arguments])
        return f"""Design test inputs only. Return a JSON array of cases, no code or expected results.
Each case is [{shape}]. Use unique descriptive snake_case names.
Each row in rows is an array in this exact order: [{", ".join(self.fields)}].
Use unsigned integers for all fields and arguments. Use 18446744073709551615 for u64::MAX.
Cover each rule, boundaries just below, at and above, and interactions.
Include empty input, ties, overrides, ordering and overflow where relevant.
Avoid duplicate inputs. Preserve arrival order.

{rule.strip()}"""

    def render(self, answer: str, reference: Callable) -> str:
        """The model controls inputs only. Never interpolate model-supplied Rust."""
        cases = json.loads(answer)
        if not isinstance(cases, list) or not cases:
            raise ValueError("expected a nonempty scenario array")
        names = set()
        inputs = set()
        tests = []
        for case in cases:
            if not isinstance(case, list) or len(case) != 2 + len(self.arguments):
                raise ValueError("expected a name, rows and exactly the declared arguments")
            name, records, *args = case
            if not isinstance(name, str) or not re.fullmatch(r"[a-z][a-z0-9_]*", name) or name in names:
                raise ValueError("expected a unique snake_case scenario name")
            if not isinstance(records, list) or any(
                not isinstance(row, list) or len(row) != len(self.fields) for row in records
            ):
                raise ValueError(f"wrong record shape for {name}")
            rows = tuple(tuple(_number(value) for value in row) for row in records)
            arguments = tuple(_number(value) for value in args)
            names.add(name)
            if (rows, arguments) in inputs:
                continue
            inputs.add((rows, arguments))
            expected = _literal(self.output, reference(rows, *arguments))
            if _literal(self.output, reference(rows, *arguments)) != expected:
                raise ValueError(f"inconsistent reference answers for {name}")
            values = []
            for row in rows:
                fields = ", ".join(
                    f"{key}: {_integer(n)}" for key, n in zip(self.fields, row, strict=True)
                )
                values.append(f"super::{self.record} {{ {fields} }}")
            params = "".join(f", {_integer(value)}" for value in arguments)
            call = f"super::{self.entry}(records{params})"
            assertion = f"assert_eq!({call}, {expected});"
            if self.output == "bool":
                assertion = f"assert!({'!' if expected == 'false' else ''}{call});"
            tests.append(f"""#[test]
fn scenario_{name}() {{
    let records = vec![{", ".join(values)}];
    {assertion}
}}""")
        return "\n\n".join(tests)


def _number(value: int) -> int:
    if type(value) is not int or not 0 <= value < 2**64:
        raise ValueError("expected a u64 integer")
    return value


def _integer(value: int) -> str:
    return "u64::MAX" if _number(value) == 2**64 - 1 else str(value)


def _literal(kind: str, value: object) -> str:
    if kind == "u64":
        return _integer(value)
    if kind == "bool" and type(value) is bool:
        return str(value).lower()
    if kind == "(u64,u64)" and isinstance(value, tuple) and len(value) == 2:
        return f"({_integer(value[0])}, {_integer(value[1])})"
    if kind.startswith("Vec<") and isinstance(value, list):
        return "vec![" + ", ".join(_literal(kind[4:-1], item) for item in value) + "]"
    raise ValueError(f"reference output does not match {kind}")


def run_scenario_pass(
    binary: Path,
    root: Path,
    path: str,
    rule: str,
    step: WorkflowHandoff,
    *,
    reference: Callable | None = None,
    generate: Callable[[str], str],
    approve: Callable[[RegressionView, str], bool],
) -> tuple[str, ...]:
    """Use a trusted independent reference taking immutable rows in declared order and scalar arguments."""
    plan = ScenarioPlan.from_step(step)
    if reference is None:
        reference = grouped_reference(step, path)
    view = inspect_tests(binary, root, path)
    source = plan.render(generate(plan.prompt(rule)), reference)
    return _apply_tests(view, source, approve)

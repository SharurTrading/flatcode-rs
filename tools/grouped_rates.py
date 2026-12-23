"""Independent grouped usage calculation from a validated architect-owned rule."""

from collections.abc import Callable
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .workflow_handoff import WorkflowHandoff


def grouped_reference(step: "WorkflowHandoff", path: str) -> Callable:
    rules = step.schema["grouped_rates"]
    rule = next(
        (
            value
            for module, value in rules.items()
            if path in (f"src/{module}.rs", f"src/{module}/tests.rs")
        ),
        None,
    )
    if (
        not rule
        or rule["entry"] != step.entry
        or step.parameters != {"minimum": "u64"}
        or step.output.replace(" ", "") != "Vec<(u64,u64)>"
    ):
        raise ValueError("expected a matching grouped_rates contract or an explicit reference")
    selection = next(item for item in step.schema["outputs"] if item["name"] == rule["selection"])
    fields = tuple(step.schema["fields"])
    key, revision, group, quantity = map(
        fields.index, (selection["key"], selection["revision"], rule["group"], rule["quantity"])
    )
    bands = tuple((band["through"], band["rate"]) for band in rule["bands"])
    bonus = rule["bonus"]

    def calculate(rows, minimum):
        latest = {}
        for row in rows:
            if row[key] not in latest or row[revision] > latest[row[key]][revision]:
                latest[row[key]] = row
        groups = {}
        for row in latest.values():
            if row[quantity]:
                total, count = groups.get(row[group], (0, 0))
                groups[row[group]] = total + row[quantity], count + 1
        awards = []
        for identity, (units, count) in groups.items():
            previous = amount = 0
            for through, rate in bands:
                amount += (min(units, through) - previous) * rate
                if units <= through:
                    break
                previous = through
            if bonus and count >= bonus["at"]:
                amount += bonus["amount"]
            amount = min(amount, 2**64 - 1)
            if amount >= minimum:
                awards.append((identity, amount))
        return sorted(awards, key=lambda pair: (-pair[1], pair[0]))

    return calculate

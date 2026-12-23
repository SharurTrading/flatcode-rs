"""Generate standalone Cargo integration tests from trusted command-line examples."""

import argparse
from pathlib import Path
import re
import subprocess
import tomllib

MAX = 2**64 - 1


def _table(data, required, optional=()):
    if not isinstance(data, dict) or not set(required) <= data.keys() <= set(required) | set(optional):
        raise ValueError(f"expected fields {required}, optional {optional}")


def _text(value):
    if not isinstance(value, str):
        raise ValueError("expected a string")
    return value


def _amount(value):
    if isinstance(value, str) and re.fullmatch(r"[0-9]{1,20}", value):
        value = int(value)
    if type(value) is not int or not 0 <= value <= MAX:
        raise ValueError("expected an unsigned 64-bit amount")
    return value


def _rows(rule, keys, *, amounts=False):
    seen = set()
    for key in keys:
        example = rule[key]
        _table(example, ("row", "output", "amount") if amounts else ("row", "output"))
        row = _text(example["row"])
        _text(example["output"])
        if not row.strip() or row in seen or "\n" in row or "\r" in row:
            raise ValueError("expected distinct single-line records")
        seen.add(row)


def _prefix(rule):
    prefix = _text(rule.get("prefix", ""))
    if prefix and not prefix.endswith("\n"):
        raise ValueError("prefix must end with a newline before the example record")
    return prefix


def _latest(rule):
    _table(rule, ("older", "newer", "tie"), ("prefix", "suffix", "withdrawn"))
    keys = ["older", "newer", "tie"]
    if "withdrawn" in rule:
        keys.append("withdrawn")
    _rows(rule, keys)
    prefix = _prefix(rule)
    suffix = _text(rule.get("suffix", ""))
    for key in keys:
        yield f"{key}_alone", prefix + rule[key]["row"] + "\n" + suffix, rule[key]["output"]
    for left, right, winner, reason in [
        ("older", "newer", "newer", "newer_revision_wins"),
        ("newer", "tie", "first", "equal_revision_keeps_first"),
        ("newer", "withdrawn", "withdrawn", "withdrawal_hides_previous_revision"),
    ]:
        if right not in rule:
            continue
        if rule[left]["output"] == rule[right]["output"]:
            raise ValueError(f"{reason} needs observably different outcomes")
        for first, second in [(left, right), (right, left)]:
            data = prefix + rule[first]["row"] + "\n" + rule[second]["row"] + "\n" + suffix
            expected = rule[first if winner == "first" else winner]["output"]
            yield f"{reason}_for_{first}_then_{second}", data, expected


def _capped_sum(rule):
    _table(rule, ("subtotal", "below", "at", "above"), ("prefix", "output_prefix", "cap"))
    cap = _amount(rule.get("cap", MAX))
    subtotal = _amount(rule["subtotal"])
    _rows(rule, ("below", "at", "above"), amounts=True)
    for position in ("below", "at", "above"):
        example = rule[position]
        total = subtotal + _amount(example["amount"])
        actual = "below" if total < cap else "above" if total > cap else "at"
        if actual != position or example["output"].count("{total}") != 1:
            raise ValueError(f"expected a sum {position} the cap and one {{total}} placeholder")
        data = _prefix(rule) + example["row"] + "\n"
        output = example["output"].replace("{total}", str(min(cap, total)))
        yield f"sum_{position}_cap", data, _text(rule.get("output_prefix", "")) + output


def _literal(text):
    escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
    return '"' + "".join(c if c.isprintable() else f"\\u{{{ord(c):x}}}" for c in escaped) + '"'


def render(plan):
    """Only trusted fixture data determines the expected stdout and input rows."""
    rules = {"latest": _latest, "capped_sum": _capped_sum}
    _table(plan, ("binary",), rules)
    binary = _text(plan["binary"])
    if not re.fullmatch(r"[a-zA-Z0-9_-]+", binary):
        raise ValueError("expected one Cargo binary name")
    tests = []
    for kind, generate in rules.items():
        if kind not in plan:
            continue
        group = plan[kind]
        if not isinstance(group, dict) or not group:
            raise ValueError("expected named rules")
        for name, rule in group.items():
            if not re.fullmatch(r"[a-z][a-z0-9_]*", name):
                raise ValueError("expected a snake_case rule name")
            for behavior, data, expected in generate(rule):
                tests.append(f"""
#[test]
fn {name}_{behavior}() {{
    check({_literal(data)}, {_literal(expected)});
}}
""")
    if not tests:
        raise ValueError("expected at least one rule")
    runner = Path(__file__).with_name("behavior_checks.rs.in").read_text(encoding="utf-8")
    return runner.replace("CARGO_BIN_EXE_TARGET", "CARGO_BIN_EXE_" + binary) + "".join(tests)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("output", type=Path, help="new tests/<name>.rs file")
    args = parser.parse_args()
    with args.plan.open("rb") as source:
        tests = render(tomllib.load(source))
    formatted = subprocess.check_output(["rustfmt", "--edition", "2024"], input=tests.encode())
    with args.output.open("xb") as file:
        file.write(formatted)


if __name__ == "__main__":
    main()

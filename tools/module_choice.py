"""Read-only catalog lookup for a local agent. The optional chooser returns advice only."""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
from collections.abc import Callable
from enum import StrEnum
from functools import cache
from pathlib import Path
from typing import NamedTuple


class Choice(StrEnum):
    """The only replies a local selector can give. Letters expire after one call."""

    A = "A"
    B = "B"
    C = "C"
    D = "D"
    E = "E"
    F = "F"
    NONE = "none"
    CLARIFY = "clarify"


class Candidate(NamedTuple):
    pin: str
    purpose: str


SLOTS = (Choice.A, Choice.B, Choice.C, Choice.D, Choice.E, Choice.F)
Chooser = Callable[[str, dict[Choice, Candidate]], Choice]


def choose_module(binary: Path, request: str, decide: Chooser | None = None) -> dict:
    """Fetch a compatible shortlist and ask for advice only for unresolved choices."""
    text = request.strip()
    if not text or text.startswith("-") or "\0" in text:
        raise ValueError("Expected a module ID or feature description")
    output = subprocess.check_output(
        [binary, "search", "--modules", "--json", "--limit", str(len(SLOTS)), text]
    )
    return advise(text, json.loads(output), decide)


def advise(request: str, report: dict, decide: Chooser | None = None) -> dict:
    """Keep the engine's order, even when the model prefers another candidate."""
    if report["conflicts"] or report["offset"]:
        raise ValueError("Expected a conflict-free first page")
    choices = {
        row["pin"]: row["purpose"]
        for row in report["results"]
        if row["use"] == "module"
        and row["compatibility"] == "Compatible"
        and not row["open_slots"]
    }
    selected = report["selected"]
    if selected is not None:
        if selected not in choices:
            raise ValueError("Selection is outside the compatible candidates")
        return {"selected": selected}
    result = {"choices": choices}
    if decide is None or len(choices) < 2:
        return result

    if len(choices) > len(SLOTS):
        raise ValueError("Too many choices for one decision")
    pins = dict(zip(SLOTS, choices, strict=False))
    reply = decide(
        request, {slot: Candidate(pin, choices[pin]) for slot, pin in pins.items()}
    )
    if isinstance(reply, Choice) and reply in pins:
        result["suggested"] = pins[reply]
    return result


def _queries(brief: str) -> list[str]:
    """Express common multi-step operations in catalog terms without choosing a pin."""
    words = set(re.findall(r"[a-z]+", brief.lower()))
    if "@" in brief and not any(c.isspace() for c in brief):
        return [brief]
    queries = []
    if words & {"smallest", "tightest", "minimum", "least"} and words & {
        "eligible", "available", "unused", "fitting", "sufficient", "capacity",
    }:
        queries.append("best fit resource pool")
    if (words & {"sum", "sums", "summed", "total", "totals", "aggregate"}
            and words & {"by", "each", "per", "grouped"}
            and words & {"cap", "capped", "saturate", "saturating", "floor", "floored"}
            and not words & {"negative", "decimal", "fractional", "floating"}
            and not re.search(r"\bsigned\s+(?:amount|value|integer|number|balance|contribution)s?\b", brief, re.I)):
        queries.append("saturating totals")
    return queries or [brief]


def assignment_shortlists(
    binary: Path, assignments: dict[str, str], *, plan: Path | None = None,
) -> dict[str, list[dict]]:
    """Offer up to three compatible extras per assignment, without installing any."""
    binary = binary.resolve(strict=True)
    provided = set()
    if plan is not None:
        with tempfile.TemporaryDirectory() as directory:
            preview = subprocess.check_output([
                binary.with_name("flatcode"), "apply", plan.resolve(strict=True),
                "--out", Path(directory) / "preview", "--preview",
            ], text=True)
        provided = set(re.findall(r"(?m)^add src/patterns/(\w+)\.rs$", preview))

    @cache
    def candidates(query: str) -> list[dict]:
        if not query or query.startswith("-") or "\0" in query:
            raise ValueError("expected an assignment description")
        report = json.loads(subprocess.check_output([
            binary, "search", "--modules", "--json", "--limit", str(len(SLOTS)), query,
        ]))
        advice = advise(query, report)
        allowed = {advice["selected"]} if "selected" in advice else set(advice["choices"])
        words = set(re.findall(r"[a-z0-9]+", query.lower()))
        offers = []
        for row in report["results"]:
            pin = row["pin"]
            module = pin.partition("@")[0].split(".")[-1]
            if pin not in allowed or module in provided:
                continue
            # Weak descriptions should be allowed to produce no suggestion.
            terms = set(module.split("_")) - {"a", "by", "of", "to", "in", "for"}
            title = set(re.findall(r"[a-z0-9]+", row.get("name", "").lower()))
            overlap = terms & words
            descriptive = len(overlap) >= 2 or (bool(overlap) and len(title & words) >= 2)
            if pin != report["selected"] and not descriptive:
                continue
            offer = {key: row[key] for key in ("pin", "purpose", "interfaces", "assumptions")}
            if row.get("evidence"):
                offer["evidence"] = row["evidence"]
            offers.append(offer)
        return offers

    result = {}
    for name, brief in assignments.items():
        if not isinstance(brief, str) or not brief.strip() or brief.strip().startswith("-") or "\0" in brief:
            raise ValueError("expected an assignment description")
        unique = {r["pin"]: r for q in _queries(brief.strip()) for r in candidates(q)}
        result[name] = list(unique.values())[:3]
    return result


def design_context(binary: Path, assignments: dict[str, str]) -> str:
    """Present optional components alongside a minimal in-memory design."""
    offers = assignment_shortlists(binary, assignments)
    starter = Path(__file__).resolve().parents[1] / "examples/blueprints/direct.toml"
    options = {name: rows for name, rows in offers.items() if rows}
    vocabulary = json.loads(subprocess.check_output([
        binary.with_name("flatcode"), "apply", "--capabilities",
    ]))
    patterns = json.dumps(vocabulary["patterns"])
    prompt = (
        "Start with direct services over slices for in-memory data. Each service supplies "
        "its own implementation and tests. Reserve workflows for shared steps or replaceable "
        "data sources. Use ordinary Rust for operations already natural in the caller's loop. "
        "Skip a helper if it adds a collection or another pass just to do arithmetic. "
        f"Only these service patterns exist: {patterns}. "
        "Put all other logic in the caller's Rust. Components are Rust helpers, never "
        "service patterns. Add only exact offered pins inside components = [] if needed. "
        "Skip helpers already supplied by a service. Fields: u64, bool, text, ids. "
        "Use business names. Example TOML:\n" + starter.read_text(encoding="utf-8")
    )
    if options:
        prompt += "\nOptional offers by assignment:\n" + json.dumps(options, separators=(",", ":"))
    return prompt


if __name__ == "__main__":
    import argparse
    import sys

    parser = argparse.ArgumentParser(description="Read a JSON map of assignments to briefs from stdin.")
    parser.add_argument("binary", type=Path, help="flatcode-dev executable")
    parser.add_argument("--plan", type=Path, help="exclude components already generated")
    args = parser.parse_args()
    assignments = json.load(sys.stdin)
    if not isinstance(assignments, dict):
        parser.error("expected a JSON object of assignment descriptions")
    print(json.dumps(assignment_shortlists(args.binary, assignments, plan=args.plan)))

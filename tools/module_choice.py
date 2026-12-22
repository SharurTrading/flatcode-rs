"""Read-only catalog lookup for a local agent. The optional chooser returns advice only."""

from __future__ import annotations

import json
import subprocess
from collections.abc import Callable
from enum import StrEnum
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

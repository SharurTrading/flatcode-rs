"""Turn one navigation request into a read-only proposal. Never run the command."""

from __future__ import annotations

import re
from collections.abc import Callable
from enum import StrEnum
from pathlib import Path


class Lookup(StrEnum):
    MAP = "map"
    ISSUES = "issues"
    CHANGES = "changes"
    FIND = "find"
    SHOW = "show"
    READ = "read"
    CONTEXT = "context"
    TRACE = "trace"
    IMPACT = "impact"
    TESTS = "tests"
    EVIDENCE = "evidence"
    DIAGNOSE = "diagnose"
    CLARIFY = "clarify"
    UNSUPPORTED = "unsupported"


_GLOBAL = {Lookup.MAP, Lookup.ISSUES, Lookup.CHANGES}
_TARGET = re.compile(
    r"(?<![\w./-])(?:[\w./-]+\.rs(?::\d+(?::\d+)?)?|"
    r"(?:record|workflow|service|policy|factory|pattern|module|tests)\.\w+|"
    r"[a-zA-Z]\w*_\w+)(?![\w/:])"
)
_PIN = re.compile(r"(?<![\w./-])(?:\w+\.)+\w+@\d+\.\d+\.\d+(?![\w-]|\.\w)")
_LOCATION = re.compile(r"(?<![\w./-])[\w./-]+\.rs:\d+(?::\d+)?(?!\w)")
_QUOTED = re.compile(r"""(?<!\w)(['"`])([^'"`\n]+)\1""")
_USAGE = re.compile(
    r"\b(?:find|locate|where|uses?|calls?|consumers?|references?)\b", re.I
)
_DOWNSTREAM = re.compile(r"\b(?:downstream|dependents?|callers?|consumers?)\b", re.I)
_UPSTREAM = re.compile(r"\b(?:upstream|depends on|dependencies|inputs?)\b", re.I)
_COMPOUND = re.compile(
    r"\b(?:then|and also|and (?:show|find|read|check|edit|run|list|trace))\b", re.I
)
_WRITE = re.compile(
    r"^(?:(?:please|can you|could you)\s+)*(?:edit|change|fix|delete|run|build|"
    r"install|deploy|rewrite|rename|update|commit|push|execute|apply|patch|write)\b",
    re.I,
)


def propose(request: str, choose: Callable[[str], Lookup]) -> tuple[str, ...] | Lookup:
    """Use the model only for intent. All targets come from the caller."""
    text = request.strip()
    if not text or text.startswith("-") or "\0" in text or len(text.splitlines()) != 1:
        return Lookup.CLARIFY
    if _WRITE.search(text):
        return Lookup.UNSUPPORTED
    if _COMPOUND.search(text):
        return Lookup.CLARIFY
    pins = _PIN.findall(text)
    locations = _LOCATION.findall(text)
    quoted = [phrase for _, phrase in _QUOTED.findall(text)]
    targets = _TARGET.findall(text)
    if any(
        item.startswith(("/", "-")) or ".." in Path(item).parts
        for item in targets + locations
    ):
        return Lookup.CLARIFY
    if (
        len(pins) > 1
        or len(quoted) > 1
        or (len(targets) > 1 and re.search(r"\bor\b", text, re.I))
    ):
        return Lookup.CLARIFY
    if pins and (text == pins[0] or _USAGE.search(text)):
        if targets or (quoted and quoted != pins) or locations:
            return Lookup.CLARIFY
        return ("flatcode", "find", pins[0])
    if len(locations) > 1:
        return Lookup.CLARIFY
    if len(locations) == 1 and re.search(r"error\[E\d+\]", text):
        return ("flatcode", "diagnose", locations[0])
    action = choose(text)
    if not isinstance(action, Lookup):
        return Lookup.CLARIFY
    if action in (Lookup.CLARIFY, Lookup.UNSUPPORTED):
        return action
    if action in _GLOBAL:
        return (
            Lookup.CLARIFY if targets or pins or quoted else ("flatcode", action.value)
        )
    if action == Lookup.FIND:
        query = (pins or quoted or [text])[0].strip()
        if query and not query.startswith("-"):
            return ("flatcode", "find", query)
        return Lookup.CLARIFY
    # A direction conflict needs clarification, even at high model confidence.
    if (action == Lookup.TRACE and _DOWNSTREAM.search(text)) or (
        action == Lookup.IMPACT and _UPSTREAM.search(text)
    ):
        return Lookup.CLARIFY
    if action == Lookup.DIAGNOSE:
        targets = locations
    if pins or not targets or (len(targets) > 1 and action != Lookup.READ):
        return Lookup.CLARIFY
    return ("flatcode", action.value, *targets)

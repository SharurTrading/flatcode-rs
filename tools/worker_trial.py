"""A local experiment in shorter worker commands. Read one proposal from stdin, never a shell."""

from __future__ import annotations

import json
import re
import shlex
import subprocess
import sys
from pathlib import Path

if __package__:
    from .tool_guard import run_proposal
else:
    from tool_guard import run_proposal


GUIDE = (
    "Flatcode guide: tasks for assignments, inspect for generated symbols, "
    "preview for proposed changes, generate for approved writes, get for one feature. "
    "Use Cargo for project checks."
)


def engine_args(args: tuple[str, ...]) -> tuple[str, ...]:
    """Keep preview and write disjoint, including when a worker forgets an argument."""
    match args:
        case ("flatcode", "tasks", *rest):
            return ("flatcode", "task", *rest)
        case ("flatcode", "inspect", *rest):
            return ("flatcode", "show", *rest)
        case ("flatcode", "preview", plan, "--out", destination):
            return ("flatcode", "apply", plan, "--out", destination, "--preview")
        case ("flatcode", "generate", plan, "--out", destination):
            return ("flatcode", "apply", plan, "--out", destination)
        case ("flatcode", "generate", "--help" | "--capabilities" as option):
            return ("flatcode", "apply", option)
        case ("flatcode", "--version" | "get" | "map" | "find" | "show" | "impact" | "issues", *_) | ("cargo", *_):
            return args
    raise PermissionError("unsupported worker command")


def run_turn(
    binary: Path, root: Path, proposal: str, *, approved: tuple[str, ...] | None = None
) -> subprocess.CompletedProcess[str]:
    """Only the trusted caller may pass the exact worker arguments approved for this turn."""
    if len(proposal.splitlines()) != 1 or "\0" in proposal:
        raise PermissionError("expected one command")
    try:
        args = tuple(shlex.split(proposal))
    except ValueError as error:
        raise PermissionError("invalid quoting") from error
    command = engine_args(args)
    result = run_proposal(binary, root, shlex.join(command), approved=command if approved == args else None)
    if args[:2] not in (("flatcode", "inspect"), ("flatcode", "tasks")):
        return result
    if result.returncode == 0 and (len(args) == 2 or args[2] == "--plan"):
        # Keep registry internals out of the application worker's menu.
        names = [name for name in result.stdout.splitlines() if not name.startswith("pattern.")]
        result.stdout = json.dumps({"names": names}) + "\n"
    elif result.returncode == 1:
        choices = re.fullmatch(r'flatcode: ambiguous name "[^"]+", use (\S+) or (\S+)', result.stderr.strip())
        if choices:
            result.stderr = json.dumps({"error": "ambiguous", "choices": choices.groups()}) + "\n"
        elif result.stderr.startswith("flatcode: unknown name "):
            result.stderr = json.dumps({"error": "unknown", "name": args[2]}) + "\n"
    return result


if __name__ == "__main__":
    binary = Path(__file__).resolve().parents[1] / "target/debug/flatcode"
    try:
        response = run_turn(binary, Path.cwd(), sys.stdin.read())
    except PermissionError as error:
        sys.exit(f"Proposal rejected: {error}")
    sys.stdout.write(response.stdout)
    sys.stderr.write(response.stderr)
    sys.exit(response.returncode)

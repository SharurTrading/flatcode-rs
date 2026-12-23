"""One focused diagnostic for a trusted checkout. Cargo owns the result."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys


def _first_failure(output: str) -> tuple[str, str | None]:
    for line in output.splitlines():
        if not line.startswith("{"):
            continue
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if not isinstance(event, dict) or event.get("reason") != "compiler-message":
            continue
        message = event.get("message")
        if not isinstance(message, dict) or message.get("level") != "error":
            continue
        rendered = message.get("rendered")
        if not isinstance(rendered, str):
            continue
        spans = message.get("spans")
        for span in spans if isinstance(spans, list) else []:
            if (isinstance(span, dict) and span.get("is_primary")
                    and isinstance(span.get("file_name"), str)
                    and isinstance(span.get("line_start"), int)):
                return rendered.strip(), f"{span['file_name']}:{span['line_start']}"
        return rendered.strip(), None

    panic = re.search(r"(?m)^---- (.+?) stdout ----\n(.*?)(?=\n---- |\nfailures:|\Z)", output, re.S)
    if panic:
        detail = panic[2].strip()
        where = re.search(r"panicked at (.+?\.rs:\d+):\d+:", detail)
        return f"{panic[1]}\n{detail}", where[1] if where else None
    lines = [line for line in output.splitlines() if not line.startswith('{"reason":')]
    return "\n".join(lines).strip() or output.strip(), None


def _context(binary: Path, root: Path, location: str) -> str:
    path, _, line = location.rpartition(":")
    if (not line.isdecimal() or not path.endswith(".rs") or path.startswith("-")
            or "\0" in path or Path(path).is_absolute() or ".." in Path(path).parts):
        return ""
    try:
        if not (root / path).resolve(strict=True).is_relative_to(root.resolve()):
            return ""
        result = subprocess.run(
            [binary, "context", location], cwd=root, capture_output=True, text=True,
            stdin=subprocess.DEVNULL,
        )
    except (OSError, RuntimeError, ValueError):
        return ""
    return result.stdout.strip() if result.returncode == 0 else ""


def feedback(binary: Path, root: Path, result: subprocess.CompletedProcess[str]) -> str:
    """Attach indexed source and one likely counterpart without modifying either."""
    if result.returncode == 0:
        return "Cargo exited successfully."
    diagnostic, location = _first_failure(result.stdout)
    context = _context(binary.absolute(), root, location) if location else ""
    if not context:
        return diagnostic
    source, _, related = context.partition("\nPossible dependencies by syntax:")
    dependencies, _, callers = related.partition("\nPossible callers by syntax:")
    if re.search(r"(?m)^\s*#\[test\]", source):
        candidates = re.findall(r"(?m)^- \w+ (.+?\.rs:\d+)$", dependencies)
    else:
        candidates = re.findall(r"(?m)^- \w+ (.+?\.rs:\d+) \| possible direct reference", callers)
    parts = [diagnostic, source]
    if candidates:
        other = _context(binary.absolute(), root, candidates[0])
        if other:
            parts.append("Possible related code (syntax match)")
            parts.append(other.partition("\nPossible dependencies by syntax:")[0])
    return "\n".join(parts)


def check(root: Path, action: str) -> subprocess.CompletedProcess[str]:
    """Keep stdout and stderr together, including the original compiler JSON."""
    if action not in ("test", "clippy"):
        raise ValueError("expected test or clippy")
    command = ["cargo", action, "--locked", "--offline", "--message-format=json"]
    if action == "clippy":
        command.extend(["--all-targets", "--", "-D", "warnings"])
    return subprocess.run(
        command, cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT, text=True, errors="replace",
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="flatcode executable")
    parser.add_argument("action", choices=["test", "clippy"])
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--full", action="store_true", help="send original output to stderr")
    args = parser.parse_args()
    result = check(args.root, args.action)
    if args.full:
        sys.stderr.write(result.stdout)
    print(feedback(args.binary.resolve(), args.root, result))
    sys.exit(result.returncode)

"""Apply narrow Cargo suggestions to a reviewed proposal in a throwaway project."""

from dataclasses import replace
import json
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory

if __package__:
    from .cargo_feedback import check
    from .tool_guard import FunctionView, RegressionView
else:
    from cargo_feedback import check
    from tool_guard import FunctionView, RegressionView


def _repair(output: str, path: str, source: bytes, start: int, end: int, *, tests: bool) -> str:
    edits = set()
    for line in output.splitlines():
        if not line.startswith("{"):
            continue
        event = json.loads(line)
        if event.get("reason") != "compiler-message":
            continue
        diagnostic = event["message"]
        code = (diagnostic.get("code") or {}).get("code")
        if diagnostic["level"] != "error" or code not in ("E0382", "clippy::manual_div_ceil"):
            continue
        suggestions = [
            child["spans"]
            for child in diagnostic["children"]
            if any(span.get("suggested_replacement") is not None for span in child["spans"])
        ]
        if len(suggestions) != 1 or len(suggestions[0]) != 1:
            continue
        span = suggestions[0][0]
        if (
            span["file_name"] != path
            or span.get("expansion")
            or span.get("suggestion_applicability") != "MachineApplicable"
        ):
            continue
        left, right = span["byte_start"], span["byte_end"]
        if not start <= left <= right <= end:
            continue
        text = span["suggested_replacement"]
        if code == "E0382" and not (tests and text == ".clone()" and start < left == right < end):
            continue
        if code == "clippy::manual_div_ceil" and (tests or ".div_ceil(" not in text):
            continue
        edits.add((left, right, text.encode()))
    proposal = source[start:end]
    previous = end + 1
    for left, right, replacement in sorted(edits, reverse=True):
        if right >= previous:
            raise ValueError("conflicting Cargo suggestions")
        proposal = proposal[: left - start] + replacement + proposal[right - start :]
        previous = left
    return proposal.decode()


def checked_proposal(view: FunctionView | RegressionView, path: str, proposal: str) -> str:
    """Stage only new test cases or a handler body. Cargo must accept the resulting project."""
    tests = isinstance(view, RegressionView)
    if tests and (view.name is not None or view.path != path):
        raise ValueError("only new application tests may receive fixture repairs")
    if not path.startswith("src/") or ".." in Path(path).parts or not path.endswith(".rs"):
        raise ValueError("expected an application source")
    with TemporaryDirectory() as directory:
        root = Path(directory) / "app"
        shutil.copytree(view.root, root, ignore=shutil.ignore_patterns(".git", "target"))
        draft = replace(view, root=root)
        file = root / path
        initial = file.read_bytes()
        stage = draft.apply_approved if tests else draft.apply_approved_body
        stage(proposal)
        result = check(root, "clippy")
        if result.returncode:
            source = file.read_bytes()
            fragment = proposal.strip().encode()
            if source.count(fragment) != 1 or fragment in initial:
                result.check_returncode()
            start = source.index(fragment)
            repaired = _repair(result.stdout, path, source, start, start + len(fragment), tests=tests)
            if repaired == proposal.strip():
                result.check_returncode()
            file.write_bytes(initial)
            stage(repaired)
            check(root, "clippy").check_returncode()
            proposal = repaired
        check(root, "test").check_returncode()
        return proposal

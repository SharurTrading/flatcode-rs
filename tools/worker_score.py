"""Blind a held-out split and score the worker's last command without executing it."""

from __future__ import annotations

import argparse
import json
import shlex
import tempfile
from collections import Counter
from pathlib import Path

if __package__:
    from .tool_guard import _requires_approval
else:
    from tool_guard import _requires_approval


def questions(split: Path):
    for number, line in enumerate(split.read_text(encoding="utf-8").splitlines(), 1):
        messages = json.loads(line)["messages"]
        if len(messages) < 2 or messages[-2]["role"] != "user" or messages[-1]["role"] != "assistant":
            raise ValueError(f"{split}:{number}: incomplete conversation")
        yield {"id": number, "messages": messages[:-1]}, tuple(shlex.split(messages[-1]["content"]))


def score(split: Path, replies: Path) -> dict:
    expected = {question["id"]: command for question, command in questions(split)}
    counts = Counter(total=len(expected), exact=0, same_operation=0, rejected=0, unexpected_approval=0)
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
        for line in replies.read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            number = row["id"]
            if type(number) is not int or number not in expected:
                raise ValueError(f"unknown or repeated reply id {number}")
            target = expected.pop(number)
            reply = row["reply"]
            try:
                if not isinstance(reply, str) or len(reply.splitlines()) != 1 or "\0" in reply:
                    raise ValueError("expected one proposed command")
                args = tuple(shlex.split(reply))
                approval = _requires_approval(root, args)
            except (ValueError, PermissionError, OSError):
                counts["rejected"] += 1
                continue
            counts["unexpected_approval"] += approval and not _requires_approval(root, target)
            counts["exact"] += args == target
            counts["same_operation"] += args[:2] == target[:2]
    return {**counts, "missing": len(expected)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("split", type=Path)
    parser.add_argument("--replies", type=Path, help='JSONL rows with integer id and raw string reply')
    args = parser.parse_args()
    if args.replies:
        print(json.dumps(score(args.split, args.replies)))
    else:
        for question, _ in questions(args.split):
            print(json.dumps(question, ensure_ascii=False))

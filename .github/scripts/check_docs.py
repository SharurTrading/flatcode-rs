#!/usr/bin/env python3
"""Check repository Markdown links, anchors and open-question issue tracking."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ISSUE_LINK_RE = re.compile(r"https://github\.com/[^/\s]+/[^/\s]+/issues/\d+")


def slugify(text: str) -> str:
    text = text.strip().lower()
    text = re.sub(r"`([^`]*)`", r"\1", text)
    text = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"[*_~]", "", text)
    text = re.sub(r"[^\w\s-]", "", text, flags=re.UNICODE)
    return text.replace(" ", "-")


def markdown_files() -> list[Path]:
    return sorted(path for path in ROOT.rglob("*.md") if "target" not in path.parts and ".git" not in path.parts)


def sections(text: str) -> dict[str, tuple[int, list[str]]]:
    result: dict[str, tuple[int, list[str]]] = {}
    lines = text.splitlines()
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.strip() != "## Open questions":
            index += 1
            continue
        start = index + 1
        body: list[str] = []
        index += 1
        while index < len(lines) and not lines[index].startswith("## "):
            body.append(lines[index])
            index += 1
        result["open questions"] = (start, body)
    return result


def main() -> int:
    errors: list[str] = []
    files = markdown_files()
    anchors: dict[Path, set[str]] = {}
    link_re = re.compile(r"!?(?:\[[^\]]*\])\(([^)\n]+)\)")
    for path in files:
        seen: dict[str, int] = {}
        found: set[str] = set()
        fence = False
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.match(r"^\s*(```|~~~)", line):
                fence = not fence
                continue
            if fence:
                continue
            match = re.match(r"^(#{1,6})\s+(.*?)\s*#*\s*$", line)
            if not match:
                continue
            slug = slugify(match.group(2))
            if slug in seen:
                seen[slug] += 1
                slug = f"{slug}-{seen[slug]}"
            else:
                seen[slug] = 0
            found.add(slug)
        anchors[path] = found
    checked = 0
    for path in files:
        lines: list[str] = []
        fence = False
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.match(r"^\s*(```|~~~)", line):
                fence = not fence
                continue
            if not fence:
                lines.append(line)
        for match in link_re.finditer("\n".join(lines)):
            raw = match.group(1).strip()
            if raw.startswith("<") and raw.endswith(">"):
                raw = raw[1:-1].strip()
            if raw.startswith(("http://", "https://", "mailto:", "tel:")):
                continue
            target = raw.split(' "', 1)[0].split(" '", 1)[0].strip()
            if not target or target.startswith("data:"):
                continue
            path_part, _, fragment = target.partition("#")
            target_path = path if not path_part else (path.parent / path_part).resolve()
            checked += 1
            if not target_path.exists():
                errors.append(f"{path.relative_to(ROOT)}: missing file {target!r}")
            elif fragment and target_path.suffix == ".md" and fragment not in anchors.get(target_path, set()):
                errors.append(f"{path.relative_to(ROOT)}: missing anchor #{fragment} in {target_path.relative_to(ROOT)}")
    for path in files:
        text = path.read_text(encoding="utf-8")
        for name, (start, body) in sections(text).items():
            linked = ISSUE_LINK_RE.search("\n".join(body))
            if not linked:
                errors.append(f"{path.relative_to(ROOT)}:{start}: '{name}' does not link a tracking issue")
    print(f"Checked {checked} relative links across {len(files)} Markdown files.")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("All relative links, anchors and open-question issue links resolve.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

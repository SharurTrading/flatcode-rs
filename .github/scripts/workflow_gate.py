#!/usr/bin/env python3
"""Validate repository issues and pull requests against the workflow policy."""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path, PurePosixPath
from typing import Any

POLICY_PATH = Path(__file__).resolve().parents[1] / "workflow-policy.json"
API_URL = os.environ.get("GITHUB_API_URL", "https://api.github.com").rstrip("/")
REPO = os.environ.get("GITHUB_REPOSITORY", "")
TOKEN = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN", "")
ATTRIBUTION_RE = re.compile(
    r"^Agent:\s*(?P<agent>[^;]+?);\s*Model:\s*(?P<model>[^;]+?)"
    r"(?:;\s*(?:Thinking|Effort):\s*(?P<level>[^;]+?))?\s*$"
)
ISSUE_URL_RE = re.compile(
    r"https://github\.com/(?P<owner>[^/\s]+)/(?P<repo>[^/\s]+)/issues/(?P<number>\d+)"
)
ISSUE_SHORT_RE = re.compile(r"(?<![\w/])#(?P<number>\d+)\b")
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$")


class GateError(RuntimeError):
    """A gate input or GitHub API failure."""


def load_policy() -> dict[str, Any]:
    return json.loads(POLICY_PATH.read_text(encoding="utf-8"))


def version_tuple(value: str) -> tuple[int, ...]:
    return tuple(int(part) for part in value.split("."))


def reviewer_version(model: str, family: str) -> tuple[int, ...] | None:
    name = re.escape(family)
    patterns = (
        rf"(?i)^GPT[\s-]*(?P<version>\d+(?:\.\d+)*)[\s-]*{name}$",
        rf"(?i)^{name}[\s-]*(?:GPT[\s-]*)?(?P<version>\d+(?:\.\d+)*)$",
    )
    for pattern in patterns:
        match = re.fullmatch(pattern, model.strip())
        if match:
            return version_tuple(match.group("version"))
    return None


def frontier_reviewer_label(policy: dict[str, Any]) -> str:
    reviewer = policy["review"]["reviewer"]
    return f"{reviewer['family']} {reviewer['minimum_version']} or better"


def accepted_reviewer_model(model: str, policy: dict[str, Any]) -> bool:
    review = policy["review"]
    reviewer = review["reviewer"]
    if model.strip() in reviewer.get("accepted_models", []):
        return True
    version = reviewer_version(model, reviewer["family"])
    return version is not None and version >= version_tuple(reviewer["minimum_version"])


def strip_html_comments(text: str) -> str:
    return re.sub(r"<!--.*?-->", "", text, flags=re.DOTALL)


def remove_fenced_code(text: str) -> str:
    lines: list[str] = []
    fence: str | None = None
    for line in text.splitlines():
        match = re.match(r"^\s*(```|~~~)", line)
        if match:
            marker = match.group(1)
            if fence is None:
                fence = marker
                lines.append("")
                continue
            if marker == fence:
                fence = None
                lines.append("")
                continue
        lines.append("" if fence is not None else line)
    return "\n".join(lines)


def normalize_heading(heading: str) -> str:
    return re.sub(r"\s+", " ", heading.strip()).casefold()


def split_sections(body: str) -> dict[str, str]:
    sections: dict[str, str] = {}
    current: str | None = None
    buffer: list[str] = []
    fence = False
    for line in strip_html_comments(body).splitlines():
        if re.match(r"^\s*(```|~~~)", line):
            fence = not fence
        match = None if fence else re.match(r"^##\s+(.+?)\s*#*\s*$", line)
        if match:
            if current is not None:
                sections[current] = "\n".join(buffer).strip()
            current = normalize_heading(match.group(1))
            buffer = []
        elif current is not None:
            buffer.append(line)
    if current is not None:
        sections[current] = "\n".join(buffer).strip()
    return sections


def issue_refs(text: str, repo: str | None = None) -> list[int]:
    repo = repo or REPO
    numbers: list[int] = []
    owner, _, name = repo.partition("/")
    for match in ISSUE_URL_RE.finditer(text):
        if match.group("owner") == owner and match.group("repo") == name:
            numbers.append(int(match.group("number")))
    for match in ISSUE_SHORT_RE.finditer(text):
        numbers.append(int(match.group("number")))
    return sorted(set(numbers))


def label_problems(labels: list[str], rules: dict[str, Any], allowed: dict[str, list[str]], kind: str) -> list[str]:
    present = set(labels)
    errors: list[str] = []
    for family in rules.get("exactly_one", []):
        matching = sorted(label for label in present if label.startswith(f"{family}:"))
        if len(matching) != 1:
            errors.append(f"{kind} needs exactly one {family}:* label; found {len(matching)}")
        elif matching[0] not in allowed.get(family, []):
            errors.append(f"{kind} has unknown {family} label {matching[0]}")
    for family in rules.get("at_least_one", []):
        matching = sorted(label for label in present if label.startswith(f"{family}:"))
        if not matching:
            errors.append(f"{kind} needs at least one {family}:* label")
        unknown = [label for label in matching if label not in allowed.get(family, [])]
        if unknown:
            errors.append(f"{kind} has unknown {family} label(s): {', '.join(unknown)}")
    return errors


def issue_problems(issue: dict[str, Any], policy: dict[str, Any]) -> list[str]:
    labels = [label["name"] for label in issue.get("labels", [])]
    rules = policy["label_rules"]["issue"]
    errors = label_problems(labels, rules, policy["labels"], "issue")
    if rules.get("requires_milestone") and not issue.get("milestone"):
        errors.append("issue needs a milestone")
    if issue.get("pull_request"):
        errors.append("target is a pull request, not an issue")
    return errors


def review_required(labels: list[str], changed_files: list[str], policy: dict[str, Any]) -> bool:
    review = policy["review"]
    if set(labels) & set(review["required_labels"]):
        return True
    for path in changed_files:
        for prefix in review["required_paths"]:
            if prefix.endswith("/") and path.startswith(prefix):
                return True
            if not prefix.endswith("/") and path == prefix:
                return True
    return False


def review_record_problems(body: str, head_sha: str | None, policy: dict[str, Any]) -> tuple[bool, list[str]]:
    review = policy["review"]
    searchable = remove_fenced_code(body)
    if review["record_marker"] not in searchable:
        return False, []
    errors: list[str] = []
    fields: dict[str, str] = {}
    wanted = {value: key for key, value in review["fields"].items()}
    for line in searchable.splitlines():
        match = re.match(r"^\s*([A-Za-z][A-Za-z ]*):\s*(.*?)\s*$", line)
        if match and match.group(1) in wanted:
            fields[wanted[match.group(1)]] = match.group(2).strip().strip("`")
    for key, label in review["fields"].items():
        if not fields.get(key):
            errors.append(f"review record is missing {label}")
    if fields.get("reviewer") and not accepted_reviewer_model(fields["reviewer"], policy):
        errors.append(f"review record reviewer must be {frontier_reviewer_label(policy)}")
    if fields.get("verdict") and fields["verdict"] != review["approved_verdict"]:
        errors.append(f"review record verdict must be {review['approved_verdict']}")
    if fields.get("commit"):
        if not re.fullmatch(r"[0-9a-fA-F]{40}", fields["commit"]):
            errors.append("review record Reviewed commit must be a 40-character commit SHA")
        elif head_sha and fields["commit"].lower() != head_sha.lower():
            errors.append("review record does not approve the current PR head commit")
    if fields.get("findings") and not re.fullmatch(r"none\.?", fields["findings"].strip(), flags=re.IGNORECASE):
        if not issue_refs(fields["findings"]):
            errors.append("review record Findings must link issues or say None")
    lines = [line for line in searchable.splitlines() if line.strip()]
    if not lines:
        errors.append("review record has no body")
    else:
        attribution = ATTRIBUTION_RE.match(lines[-1].strip())
        if not attribution:
            errors.append("review record must end with a Law 5 attribution line")
        else:
            values = [attribution.group("agent"), attribution.group("model"), attribution.group("level") or ""]
            if any(any(char in value for char in "<>") for value in values):
                errors.append("review record attribution contains a placeholder")
            model = attribution.group("model").strip()
            if not accepted_reviewer_model(model, policy):
                errors.append(f"review record attribution model must be {frontier_reviewer_label(policy)}")
            if fields.get("reviewer") and model != fields["reviewer"]:
                errors.append("review record Reviewer and attribution Model must match")
    return True, errors


def section_problems(
    body: str,
    labels: list[str],
    changed_files: list[str],
    snippet_required: bool,
    policy: dict[str, Any],
) -> tuple[list[str], list[int], list[int]]:
    errors: list[str] = []
    pr_policy = policy["pull_request"]
    sections = split_sections(body)
    needs_review = review_required(labels, changed_files, policy)
    required = list(pr_policy["required_sections"])
    if needs_review:
        required.extend(pr_policy["review_required_sections"])
    if snippet_required:
        required.append(pr_policy["snippet_section"])
    for name in required:
        key = normalize_heading(name)
        if not sections.get(key):
            errors.append(f"PR body needs a non-empty '{name}' section")
    linked_key = normalize_heading(pr_policy["issue_section"])
    linked_refs = issue_refs(sections.get(linked_key, ""))
    if not linked_refs:
        errors.append("PR must link at least one issue under 'Linked issues'")
    follow_key = normalize_heading(pr_policy["follow_ups_section"])
    follow_content = sections.get(follow_key, "").strip()
    follow_refs: list[int] = []
    if follow_content:
        if re.fullmatch(r"none\.?", follow_content, flags=re.IGNORECASE):
            pass
        else:
            follow_refs = issue_refs(follow_content)
            if not follow_refs:
                errors.append("'Follow-ups' must list issue links or say 'None.'")
    return errors, linked_refs, follow_refs


def parse_manifest(manifest_path: str, text: str, policy: dict[str, Any]) -> tuple[list[str], dict[str, Any]]:
    errors: list[str] = []
    batch = policy["snippet_batch"]
    match = re.match(batch["manifest_pattern"], manifest_path)
    if not match:
        return [f"invalid batch manifest path {manifest_path}"], {}
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as exc:
        return [f"{manifest_path}: invalid TOML: {exc}"], {}
    allowed_top = {"schema", "id", "title", "summary", "packages"}
    unknown_top = sorted(set(data) - allowed_top)
    if unknown_top:
        errors.append(f"{manifest_path}: unknown field(s): {', '.join(unknown_top)}")
    if type(data.get("schema")) is not int or data.get("schema") != batch["allowed_schema"]:
        errors.append(f"{manifest_path}: schema must be {batch['allowed_schema']}")
    if data.get("id") != match.group(1):
        errors.append(f"{manifest_path}: id must match the file name")
    for field in ("title", "summary"):
        if not isinstance(data.get(field), str) or not data[field].strip():
            errors.append(f"{manifest_path}: {field} must be a non-empty string")
    packages = data.get("packages")
    if not isinstance(packages, list) or not packages:
        errors.append(f"{manifest_path}: packages must be a non-empty list")
        packages = []
    for index, package in enumerate(packages, start=1):
        if not isinstance(package, dict):
            errors.append(f"{manifest_path}: packages[{index}] must be a table")
            continue
        unknown = sorted(set(package) - {"snippet", "version", "path"})
        if unknown:
            errors.append(f"{manifest_path}: packages[{index}] has unknown field(s): {', '.join(unknown)}")
        for field in ("snippet", "version", "path"):
            if not isinstance(package.get(field), str) or not package[field].strip():
                errors.append(f"{manifest_path}: packages[{index}].{field} must be a non-empty string")
        version = package.get("version")
        if isinstance(version, str) and version and not VERSION_RE.fullmatch(version):
            errors.append(f"{manifest_path}: packages[{index}].version is not an exact semantic version")
    return errors, data


def safe_package_path(path: str, policy: dict[str, Any]) -> bool:
    batch = policy["snippet_batch"]
    if not path.startswith(batch["registry_prefix"]) or path.startswith(batch["batch_dir"]):
        return False
    if path.endswith("/") or path.startswith("/") or "//" in path:
        return False
    pure = PurePosixPath(path)
    if any(part in ("", ".", "..") for part in pure.parts):
        return False
    if not re.fullmatch(r"[A-Za-z0-9._/-]+", path):
        return False
    return str(pure) == path


def snippet_trigger_files(changed_files: list[str], policy: dict[str, Any]) -> list[str]:
    batch = policy["snippet_batch"]
    exempt = set(batch["exempt_readmes"])
    triggers: list[str] = []
    for path in changed_files:
        if not path.startswith(batch["registry_prefix"]):
            continue
        if path in exempt or re.fullmatch(batch["exempt_language_readme_pattern"], path):
            continue
        triggers.append(path)
    return triggers


def validate_snippet_batch(
    manifest_texts: dict[str, str],
    tree_paths: set[str],
    changed_files: list[str],
    policy: dict[str, Any],
) -> list[str]:
    batch = policy["snippet_batch"]
    errors: list[str] = []
    package_paths: dict[str, str] = {}
    seen_snippets: dict[str, str] = {}
    for manifest_path, text in manifest_texts.items():
        manifest_errors, data = parse_manifest(manifest_path, text, policy)
        errors.extend(manifest_errors)
        if not data:
            continue
        for package in data.get("packages", []) if isinstance(data.get("packages"), list) else []:
            if not isinstance(package, dict):
                continue
            snippet = package.get("snippet")
            version = package.get("version")
            path = package.get("path")
            if not all(isinstance(value, str) and value for value in (snippet, version, path)):
                continue
            if snippet in seen_snippets:
                errors.append(f"duplicate snippet ID {snippet} in {manifest_path} and {seen_snippets[snippet]}")
            else:
                seen_snippets[snippet] = manifest_path
            if path in package_paths:
                errors.append(f"package path {path} appears in {manifest_path} and {package_paths[path]}")
            else:
                package_paths[path] = manifest_path
            if not safe_package_path(path, policy):
                errors.append(f"{manifest_path}: unsafe or invalid package path {path}")
    for manifest_path in manifest_texts:
        changed_manifest = manifest_path in changed_files
        if not changed_manifest:
            errors.append(f"{manifest_path}: batch manifest must be changed in the PR")
    trigger_files = snippet_trigger_files(changed_files, policy)
    manifest_paths = [path for path in trigger_files if re.match(batch["manifest_pattern"], path)]
    stray_batch_files = [
        path for path in trigger_files if path.startswith(batch["batch_dir"]) and not re.match(batch["manifest_pattern"], path)
    ]
    if stray_batch_files:
        errors.append(f"registry/batches/ may only contain batch manifests and its README: {', '.join(stray_batch_files)}")
    package_changes = [path for path in trigger_files if not path.startswith(batch["batch_dir"])]
    if package_changes and not manifest_texts:
        errors.append("changed registry packages need a changed batch manifest")
    if manifest_paths and not manifest_texts:
        errors.append("changed batch manifest was not available for validation")
    for package_path in package_paths:
        required_files = [f"{package_path}/{name}" for name in batch["required_package_files"]]
        for required in required_files:
            if required not in tree_paths:
                errors.append(f"package {package_path} is missing {required.removeprefix(package_path + '/')}")
        for directory in batch["required_package_dirs"]:
            prefix = f"{package_path}/{directory}/"
            if not any(path.startswith(prefix) for path in tree_paths):
                errors.append(f"package {package_path} is missing a non-empty {directory}/ directory")
    if package_paths:
        for changed in package_changes:
            if not any(changed == path or changed.startswith(path + "/") for path in package_paths):
                errors.append(f"changed registry file {changed} is not inside a package listed by a changed batch manifest")
    elif package_changes:
        errors.append("changed registry packages need a changed batch manifest")
    return errors


class Api:
    def __init__(self) -> None:
        if not REPO or "/" not in REPO:
            raise GateError("GITHUB_REPOSITORY is missing or invalid")
        if not TOKEN:
            raise GateError("GH_TOKEN or GITHUB_TOKEN is required")

    def request(self, method: str, path: str, *, accept: str = "application/vnd.github+json", data: Any | None = None) -> tuple[int, Any]:
        body = None if data is None else json.dumps(data).encode("utf-8")
        request = urllib.request.Request(
            f"{API_URL}{path}",
            data=body,
            method=method,
            headers={
                "Authorization": f"Bearer {TOKEN}",
                "Accept": accept,
                "X-GitHub-Api-Version": "2022-11-28",
                "User-Agent": "flatcode-workflow-gate",
                "Content-Type": "application/json",
            },
        )
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                raw = response.read()
                if accept.endswith("raw"):
                    return response.status, raw.decode("utf-8")
                return response.status, json.loads(raw) if raw else None
        except urllib.error.HTTPError as exc:
            detail = exc.read().decode("utf-8", errors="replace")
            raise GateError(f"GitHub API {method} {path} failed with {exc.code}: {detail}") from exc

    def get(self, path: str) -> Any:
        _, data = self.request("GET", path)
        return data

    def get_all(self, path: str) -> list[Any]:
        sep = "&" if "?" in path else "?"
        items: list[Any] = []
        page = 1
        while True:
            batch = self.get(f"{path}{sep}per_page=100&page={page}")
            if not isinstance(batch, list):
                raise GateError(f"GitHub API GET {path} returned a non-list")
            items.extend(batch)
            if len(batch) < 100:
                return items
            page += 1

    def raw(self, path: str) -> str:
        _, text = self.request("GET", path, accept="application/vnd.github.raw")
        return text

    def post(self, path: str, data: Any) -> Any:
        _, result = self.request("POST", path, data=data)
        return result

    def delete(self, path: str) -> None:
        self.request("DELETE", path)


def render_errors(title: str, errors: list[str]) -> None:
    print(title, file=sys.stderr)
    for error in errors:
        print(f"  - {error}", file=sys.stderr)


def load_event() -> dict[str, Any]:
    path = os.environ.get("GITHUB_EVENT_PATH")
    if not path:
        raise GateError("GITHUB_EVENT_PATH is not set")
    return json.loads(Path(path).read_text(encoding="utf-8"))


def issue_number_from_event(event: dict[str, Any]) -> int | None:
    issue = event.get("issue")
    if not isinstance(issue, dict):
        return None
    number = issue.get("number")
    return int(number) if isinstance(number, int) else None


def pr_number_from_event(event: dict[str, Any], event_name: str) -> int | None:
    if event_name in ("pull_request_target", "pull_request"):
        pr = event.get("pull_request")
        return int(pr["number"]) if isinstance(pr, dict) else None
    if event_name == "issue_comment":
        issue = event.get("issue")
        if isinstance(issue, dict) and issue.get("pull_request"):
            return int(issue["number"])
        return None
    return None


def check_issue(api: Api, number: int, policy: dict[str, Any]) -> int:
    issue = api.get(f"/repos/{REPO}/issues/{number}")
    if issue.get("state") == "closed":
        print(f"Issue #{number} is closed; no triage label changes.")
        return 0
    errors = issue_problems(issue, policy)
    labels = {label["name"] for label in issue.get("labels", [])}
    status_label = policy["status"]["needs_triage"]
    if errors:
        if status_label not in labels:
            api.post(f"/repos/{REPO}/issues/{number}/labels", {"labels": [status_label]})
        render_errors(f"Issue Gate failed for #{number}:", errors)
        return 1
    if status_label in labels:
        api.delete(f"/repos/{REPO}/issues/{number}/labels/{urllib.parse.quote(status_label, safe='')}")
    print(f"Issue #{number} satisfies the workflow policy.")
    return 0


def label_actor(api: Api, number: int, label: str) -> str | None:
    actor = None
    for event in api.get_all(f"/repos/{REPO}/issues/{number}/events"):
        if event.get("event") == "labeled" and (event.get("label") or {}).get("name") == label:
            actor = (event.get("actor") or {}).get("login")
    return actor


def check_review_record(api: Api, number: int, head_sha: str, pr: dict[str, Any], policy: dict[str, Any]) -> list[str]:
    review = policy["review"]
    labels = {label["name"] for label in pr.get("labels", [])}
    if review["approved_label"] not in labels:
        return [f"review is required; apply {review['approved_label']} only after a frontier approval of this commit"]
    maintainers = set(review.get("maintainers") or [])
    if not maintainers:
        return ["review policy has no configured maintainers; refusing to accept approval"]
    actor = label_actor(api, number, review["approved_label"])
    if actor not in maintainers:
        return [
            f"{review['approved_label']} must be applied by a configured maintainer; "
            f"the latest labeling event actor was {actor or 'unknown'}"
        ]
    comments = api.get_all(f"/repos/{REPO}/issues/{number}/comments")
    found = False
    failures: list[str] = []
    for comment in comments:
        is_record, errors = review_record_problems(comment.get("body") or "", head_sha, policy)
        if not is_record:
            continue
        found = True
        login = (comment.get("user") or {}).get("login")
        if login not in maintainers:
            errors.append(f"review record author {login or 'unknown'} is not a configured maintainer")
        if errors:
            failures.extend(errors)
        else:
            return []
    if not found:
        return ["review is required; a PR comment must contain the frontier review record for this commit"]
    return sorted(set(failures)) or ["review record is invalid"]


def check_pr(api: Api, number: int, policy: dict[str, Any]) -> int:
    pr = api.get(f"/repos/{REPO}/pulls/{number}")
    labels = [label["name"] for label in pr.get("labels", [])]
    body = pr.get("body") or ""
    head_sha = pr["head"]["sha"]
    changed_files = [item["filename"] for item in api.get_all(f"/repos/{REPO}/pulls/{number}/files")]
    errors = label_problems(labels, policy["label_rules"]["pull_request"], policy["labels"], "PR")
    triggers = snippet_trigger_files(changed_files, policy)
    type_labels = {label for label in labels if label.startswith("type:")}
    if triggers and type_labels != {"type:snippet"}:
        errors.append("registry content changes require the type:snippet label")
    if "type:snippet" in type_labels and not triggers:
        errors.append("a type:snippet PR must change registry content")
    for type_label in sorted(type_labels):
        for required_area in policy["label_rules"]["pull_request"].get("type_required_areas", {}).get(type_label, []):
            if required_area not in labels:
                errors.append(f"PR with {type_label} needs {required_area}")
    snippet_required = bool(triggers) or "type:snippet" in type_labels
    section_errors, linked_refs, follow_refs = section_problems(body, labels, changed_files, snippet_required, policy)
    errors.extend(section_errors)
    issue_cache: dict[int, dict[str, Any]] = {}

    def fetch_issue(ref: int) -> dict[str, Any] | None:
        if ref not in issue_cache:
            try:
                issue_cache[ref] = api.get(f"/repos/{REPO}/issues/{ref}")
            except GateError as exc:
                if "failed with 404" in str(exc):
                    issue_cache[ref] = {}
                else:
                    raise
        return issue_cache[ref] or None

    linked_open = False
    for ref in sorted(set(linked_refs) | set(follow_refs)):
        issue = fetch_issue(ref)
        if not issue:
            errors.append(f"issue #{ref} does not exist")
            continue
        for error in issue_problems(issue, policy):
            errors.append(f"issue #{ref}: {error}")
        if ref in linked_refs and issue.get("state") == "open":
            linked_open = True
        if ref in follow_refs and issue.get("state") != "open":
            errors.append(f"follow-up issue #{ref} is not open")
    if linked_refs and not linked_open:
        errors.append("at least one linked issue must be open")
    needs_review = review_required(labels, changed_files, policy)
    if needs_review:
        errors.extend(check_review_record(api, number, head_sha, pr, policy))
    if snippet_required:
        manifests: dict[str, str] = {}
        manifest_paths = [path for path in triggers if re.match(policy["snippet_batch"]["manifest_pattern"], path)]
        for path in manifest_paths:
            manifests[path] = api.raw(f"/repos/{REPO}/contents/{urllib.parse.quote(path, safe='/')}?ref={head_sha}")
        tree = api.get(f"/repos/{REPO}/git/trees/{head_sha}?recursive=1")
        if tree.get("truncated"):
            errors.append("repository tree is truncated; snippet batch validation cannot confirm package structure")
        tree_paths = {entry["path"] for entry in tree.get("tree", []) if entry.get("type") == "blob"}
        errors.extend(validate_snippet_batch(manifests, tree_paths, changed_files, policy))
        sections = split_sections(body)
        snippet_section = sections.get(normalize_heading(policy["pull_request"]["snippet_section"]), "")
        if manifest_paths and not any(path in snippet_section for path in manifest_paths):
            errors.append("'Snippet batch' must name at least one changed batch manifest")
    if errors:
        render_errors(f"PR Gate failed for #{number}:", errors)
        return 1
    print(f"PR #{number} satisfies the workflow policy.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["pr", "issue"])
    parser.add_argument("--number", type=int, help="Override the number from the GitHub event")
    args = parser.parse_args()
    policy = load_policy()
    api = Api()
    event = {} if args.number else load_event()
    event_name = os.environ.get("GITHUB_EVENT_NAME", "")
    if args.mode == "issue":
        number = args.number or issue_number_from_event(event)
        if number is None:
            raise GateError("no issue number in the event")
        return check_issue(api, number, policy)
    number = args.number or pr_number_from_event(event, event_name)
    if number is None:
        print("No pull request in this event; nothing to gate.")
        return 0
    return check_pr(api, number, policy)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except GateError as error:
        print(f"Workflow gate error: {error}", file=sys.stderr)
        sys.exit(1)

import contextlib
import copy
import io
import unittest
import urllib.parse

import workflow_gate
from workflow_gate import (
    check_pr,
    issue_problems,
    issue_refs,
    label_problems,
    load_policy,
    review_record_problems,
    section_problems,
    snippet_trigger_files,
    validate_snippet_batch,
)

POLICY = load_policy()
HEAD = "0123456789abcdef0123456789abcdef01234567"
MAINTAINER = "BurnOutTrader"


def issue_labels():
    return ["type:architecture", "difficulty:large", "priority:p0", "area:architecture"]


class LabelRulesTest(unittest.TestCase):
    def test_valid_issue_labels_pass(self):
        self.assertEqual(label_problems(issue_labels(), POLICY["label_rules"]["issue"], POLICY["labels"], "issue"), [])

    def test_missing_priority_and_area_fail(self):
        errors = label_problems(["type:architecture", "difficulty:large"], POLICY["label_rules"]["issue"], POLICY["labels"], "issue")
        self.assertEqual(len(errors), 2)

    def test_multiple_types_fail(self):
        labels = issue_labels() + ["type:workflow"]
        errors = label_problems(labels, POLICY["label_rules"]["issue"], POLICY["labels"], "issue")
        self.assertTrue(any("exactly one type" in error for error in errors))

    def test_issue_requires_milestone(self):
        issue = {"labels": [{"name": name} for name in issue_labels()], "milestone": None}
        self.assertEqual(issue_problems(issue, POLICY), ["issue needs a milestone"])
        issue["milestone"] = {"title": "M1"}
        self.assertEqual(issue_problems(issue, POLICY), [])


class ReviewRecordTest(unittest.TestCase):
    def test_valid_record(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra; Thinking: high\n"
        )
        found, errors = review_record_problems(body, HEAD, POLICY)
        self.assertTrue(found)
        self.assertEqual(errors, [])

    def test_later_astra_version_is_accepted(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.4 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.4 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertEqual(errors, [])

    def test_newer_astra_major_version_is_accepted(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 7 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 7 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertEqual(errors, [])

    def test_older_astra_version_is_rejected(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.2 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.2 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertTrue(any("must be Astra 6.3 or better" in error for error in errors))

    def test_reviewer_and_model_must_match(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.4 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertIn("review record Reviewer and attribution Model must match", errors)

    def test_policy_can_accept_an_additional_frontier_model(self):
        policy = copy.deepcopy(POLICY)
        policy["review"]["reviewer"]["accepted_models"] = ["GPT 6.2 Astra"]
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.2 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.2 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, policy)
        self.assertEqual(errors, [])

    def test_scope_and_findings_are_required(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertIn("review record is missing Scope", errors)

    def test_findings_must_link_issues_or_say_none(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: follow up later\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertTrue(any("Findings" in error for error in errors))

    def test_findings_with_issue_links_pass(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: Follow-ups tracked in #2\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertEqual(errors, [])

    def test_commit_must_be_full_sha(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            "Reviewed commit: abc123\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        _, errors = review_record_problems(body, None, POLICY)
        self.assertTrue(any("40-character" in error for error in errors))

    def test_stale_commit_fails(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            "Reviewed commit: " + "f" * 40 + "\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )
        found, errors = review_record_problems(body, HEAD, POLICY)
        self.assertTrue(found)
        self.assertTrue(any("current PR head" in error for error in errors))

    def test_missing_attribution_fails(self):
        body = (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {HEAD}\n"
            "Scope: M1 baseline\n"
            "Findings: None\n"
        )
        _, errors = review_record_problems(body, HEAD, POLICY)
        self.assertTrue(any("attribution" in error for error in errors))

    def test_marker_in_code_is_not_a_record(self):
        body = "```text\n<!-- flatcode:frontier-review -->\nReviewer: GPT 6.3 Astra\n```\n"
        found, _ = review_record_problems(body, HEAD, POLICY)
        self.assertFalse(found)


class SectionTest(unittest.TestCase):
    def body(self, follow_ups):
        return (
            "## Summary\nChange.\n\n"
            "## Linked issues\nCloses #1\n\n"
            "## Scope and non-goals\nScope.\n\n"
            "## Architecture impact\nNone.\n\n"
            "## Validation\n`cargo +1.100.1 test` passed.\n\n"
            "## Follow-ups\n" + follow_ups + "\n"
        )

    def test_follow_ups_need_issue_or_none(self):
        errors, linked, follow = section_problems(self.body("None."), ["type:architecture"], [], False, POLICY)
        self.assertEqual(errors, [])
        self.assertEqual(linked, [1])
        self.assertEqual(follow, [])
        errors, _, follow = section_problems(self.body("Something later."), ["type:architecture"], [], False, POLICY)
        self.assertTrue(any("Follow-ups" in error for error in errors))
        self.assertEqual(follow, [])

    def test_architecture_impact_is_required_for_architecture_pr(self):
        body = self.body("None.")
        body = body.replace("## Architecture impact\nNone.\n\n", "")
        errors, _, _ = section_problems(body, ["type:architecture"], [], False, POLICY)
        self.assertTrue(any("Architecture impact" in error for error in errors))

    def test_follow_up_with_issue_passes(self):
        errors, _, follow = section_problems(self.body("Follow-up in #2."), ["type:architecture"], [], False, POLICY)
        self.assertEqual(errors, [])
        self.assertEqual(follow, [2])


class SnippetBatchTest(unittest.TestCase):
    manifest_path = "registry/batches/batch-test.toml"
    package = "registry/rust/collections/binary_search"
    manifest = (
        'schema = 1\n'
        'id = "batch-test"\n'
        'title = "Test batch"\n'
        'summary = "Tests the batch gate."\n\n'
        '[[packages]]\n'
        'snippet = "collections.binary_search"\n'
        'version = "1.3.0"\n'
        f'path = "{package}"\n'
    )
    tree = {
        manifest_path,
        f"{package}/manifest.toml",
        f"{package}/implementation/lib.rs",
        f"{package}/validation/test.rs",
        f"{package}/evidence/registry/receipt.toml",
    }

    def test_valid_batch(self):
        changed = [self.manifest_path, f"{self.package}/implementation/lib.rs"]
        self.assertEqual(validate_snippet_batch({self.manifest_path: self.manifest}, self.tree, changed, POLICY), [])

    def test_missing_evidence_directory(self):
        tree = set(self.tree)
        tree.discard(f"{self.package}/evidence/registry/receipt.toml")
        errors = validate_snippet_batch({self.manifest_path: self.manifest}, tree, [self.manifest_path], POLICY)
        self.assertTrue(any("evidence/registry" in error for error in errors))

    def test_unlisted_package_change(self):
        other = "registry/rust/other/file.rs"
        errors = validate_snippet_batch(
            {self.manifest_path: self.manifest},
            self.tree | {other},
            [self.manifest_path, other],
            POLICY,
        )
        self.assertTrue(any("not inside a package" in error for error in errors))

    def test_manifest_id_mismatch(self):
        manifest = self.manifest.replace('id = "batch-test"', 'id = "other"')
        errors = validate_snippet_batch({self.manifest_path: manifest}, self.tree, [self.manifest_path], POLICY)
        self.assertTrue(any("id must match" in error for error in errors))

    def test_duplicate_snippet_id_across_versions_fails(self):
        extra = (
            '\n[[packages]]\n'
            'snippet = "collections.binary_search"\n'
            'version = "1.4.0"\n'
            f'path = "{self.package}"\n'
        )
        errors = validate_snippet_batch({self.manifest_path: self.manifest + extra}, self.tree, [self.manifest_path], POLICY)
        self.assertTrue(any("duplicate snippet ID" in error for error in errors))

    def test_batch_directory_rejects_extra_files(self):
        errors = validate_snippet_batch(
            {self.manifest_path: self.manifest},
            self.tree,
            [self.manifest_path, "registry/batches/notes.md"],
            POLICY,
        )
        self.assertTrue(any("may only contain batch manifests" in error for error in errors))


class TriggerTest(unittest.TestCase):
    def test_readmes_are_not_snippet_changes(self):
        changed = ["registry/README.md", "registry/rust/README.md", "registry/batches/README.md"]
        self.assertEqual(snippet_trigger_files(changed, POLICY), [])
        self.assertEqual(snippet_trigger_files(["registry/rust/foo/bar.rs"], POLICY), ["registry/rust/foo/bar.rs"])

    def test_issue_refs_parse(self):
        self.assertEqual(issue_refs("Closes #12 and https://github.com/SharurTrading/flatcode-rs/issues/7", "SharurTrading/flatcode-rs"), [7, 12])


class FakeApi:
    def __init__(self, pr, files, issues, comments=None, raw_files=None, tree_paths=None, events=None):
        self.pr = pr
        self.files = files
        self.issues = issues
        self.comments = comments or []
        self.raw_files = raw_files or {}
        self.tree_paths = tree_paths or set()
        self.events = events if events is not None else [
            {"event": "labeled", "label": {"name": "review:astra-approved"}, "actor": {"login": MAINTAINER}}
        ]

    def get(self, path):
        if path == f"/repos/{TEST_REPO}/pulls/10":
            return self.pr
        match = urllib.parse.unquote(path).removesuffix("?recursive=1")
        issue = match.removeprefix(f"/repos/{TEST_REPO}/issues/")
        if issue.isdigit():
            return self.issues.get(int(issue), {})
        if path.startswith(f"/repos/{TEST_REPO}/git/trees/") and path.endswith("?recursive=1"):
            return {"tree": [{"path": item, "type": "blob"} for item in self.tree_paths], "truncated": False}
        raise AssertionError(path)

    def get_all(self, path):
        if path == f"/repos/{TEST_REPO}/pulls/10/files":
            return [{"filename": name} for name in self.files]
        if path == f"/repos/{TEST_REPO}/issues/10/comments":
            return self.comments
        if path == f"/repos/{TEST_REPO}/issues/10/events":
            return self.events
        raise AssertionError(path)

    def raw(self, path):
        prefix = f"/repos/{TEST_REPO}/contents/"
        suffix = f"?ref={HEAD}"
        if not path.startswith(prefix) or not path.endswith(suffix):
            raise AssertionError(path)
        relative = urllib.parse.unquote(path[len(prefix):-len(suffix)])
        return self.raw_files[relative]


TEST_REPO = "Owner/repo"


class PullRequestGateTest(unittest.TestCase):
    manifest_path = SnippetBatchTest.manifest_path
    package = SnippetBatchTest.package

    def setUp(self):
        self.previous_repo = workflow_gate.REPO
        workflow_gate.REPO = TEST_REPO
        self.so = io.StringIO()
        self.se = io.StringIO()

    def tearDown(self):
        workflow_gate.REPO = self.previous_repo

    def issue(self):
        return {
            "state": "open",
            "labels": [{"name": name} for name in issue_labels()],
            "milestone": {"title": "M1"},
        }

    def review_body(self, commit=HEAD):
        return (
            "<!-- flatcode:frontier-review -->\n"
            "Reviewer: GPT 6.3 Astra\n"
            "Verdict: Approved\n"
            f"Reviewed commit: {commit}\n"
            "Scope: test\n"
            "Findings: None\n"
            "Agent: astra-reviewer; Model: GPT 6.3 Astra\n"
        )

    def review_comment(self, commit=HEAD, login=MAINTAINER):
        return {"body": self.review_body(commit), "user": {"login": login}}

    def body(self, *, architecture=False, snippet_section=None):
        sections = [
            "## Summary\nGate test.",
            "## Linked issues\nCloses #1",
            "## Scope and non-goals\nThis test only.",
            "## Validation\nThe gate under test ran.",
        ]
        if architecture:
            sections.append("## Architecture impact\nTest only.")
        if snippet_section is not None:
            sections.append("## Snippet batch\n" + snippet_section)
        sections.append("## Follow-ups\nNone.")
        return "\n\n".join(sections) + "\n"

    def pr(self, labels, body):
        return {"head": {"sha": HEAD}, "labels": [{"name": name} for name in labels], "body": body}

    def run_gate(self, pr, files, comments=None, raw_files=None, tree_paths=None, events=None):
        api = FakeApi(
            pr, files, {1: self.issue()}, comments=comments, raw_files=raw_files, tree_paths=tree_paths, events=events
        )
        with contextlib.redirect_stdout(self.so), contextlib.redirect_stderr(self.se):
            return check_pr(api, 10, POLICY)

    def test_non_review_pr_passes(self):
        code = self.run_gate(
            self.pr(["type:chore", "difficulty:small", "area:architecture"], self.body()),
            ["src/lib.rs"],
        )
        self.assertEqual(code, 0, self.se.getvalue())

    def test_review_pr_passes_with_current_record(self):
        code = self.run_gate(
            self.pr(
                ["type:architecture", "difficulty:medium", "area:architecture", "review:astra-approved"],
                self.body(architecture=True),
            ),
            ["docs/design/architecture-model.md"],
            comments=[self.review_comment()],
        )
        self.assertEqual(code, 0, self.se.getvalue())

    def test_review_pr_requires_label(self):
        code = self.run_gate(
            self.pr(["type:architecture", "difficulty:medium", "area:architecture"], self.body(architecture=True)),
            ["docs/design/architecture-model.md"],
            comments=[self.review_comment()],
        )
        self.assertEqual(code, 1)
        self.assertIn("review:astra-approved", self.se.getvalue())

    def test_stale_review_fails(self):
        code = self.run_gate(
            self.pr(
                ["type:architecture", "difficulty:medium", "area:architecture", "review:astra-approved"],
                self.body(architecture=True),
            ),
            ["docs/design/architecture-model.md"],
            comments=[self.review_comment("f" * 40)],
        )
        self.assertEqual(code, 1)
        self.assertIn("current PR head", self.se.getvalue())

    def test_review_label_actor_must_be_maintainer(self):
        code = self.run_gate(
            self.pr(
                ["type:architecture", "difficulty:medium", "area:architecture", "review:astra-approved"],
                self.body(architecture=True),
            ),
            ["docs/design/architecture-model.md"],
            comments=[self.review_comment()],
            events=[{"event": "labeled", "label": {"name": "review:astra-approved"}, "actor": {"login": "mallory"}}],
        )
        self.assertEqual(code, 1)
        self.assertIn("configured maintainer", self.se.getvalue())

    def test_review_record_author_must_be_maintainer(self):
        code = self.run_gate(
            self.pr(
                ["type:architecture", "difficulty:medium", "area:architecture", "review:astra-approved"],
                self.body(architecture=True),
            ),
            ["docs/design/architecture-model.md"],
            comments=[self.review_comment(login="mallory")],
        )
        self.assertEqual(code, 1)
        self.assertIn("review record author mallory", self.se.getvalue())

    def test_snippet_pr_requires_area_registry(self):
        code = self.run_gate(
            self.pr(
                ["type:snippet", "difficulty:medium", "area:architecture", "review:astra-approved"],
                self.body(architecture=True, snippet_section=f"Manifest: {self.manifest_path}"),
            ),
            [self.manifest_path, f"{self.package}/implementation/lib.rs"],
            comments=[self.review_comment()],
            raw_files={self.manifest_path: SnippetBatchTest.manifest},
            tree_paths=SnippetBatchTest.tree,
        )
        self.assertEqual(code, 1)
        self.assertIn("needs area:registry", self.se.getvalue())

    def test_snippet_batch_pr_passes(self):
        code = self.run_gate(
            self.pr(
                ["type:snippet", "difficulty:medium", "area:registry", "review:astra-approved"],
                self.body(architecture=True, snippet_section=f"Manifest: {self.manifest_path}"),
            ),
            [self.manifest_path, f"{self.package}/implementation/lib.rs"],
            comments=[self.review_comment()],
            raw_files={self.manifest_path: SnippetBatchTest.manifest},
            tree_paths=SnippetBatchTest.tree,
        )
        self.assertEqual(code, 0, self.se.getvalue())

    def test_snippet_batch_requires_manifest_reference(self):
        code = self.run_gate(
            self.pr(
                ["type:snippet", "difficulty:medium", "area:registry", "review:astra-approved"],
                self.body(architecture=True, snippet_section="Batch contents are listed in the issue."),
            ),
            [self.manifest_path, f"{self.package}/implementation/lib.rs"],
            comments=[self.review_comment()],
            raw_files={self.manifest_path: SnippetBatchTest.manifest},
            tree_paths=SnippetBatchTest.tree,
        )
        self.assertEqual(code, 1)
        self.assertIn("Snippet batch", self.se.getvalue())


if __name__ == "__main__":
    unittest.main()

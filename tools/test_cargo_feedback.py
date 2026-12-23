import json
from pathlib import Path
from subprocess import CompletedProcess
import tempfile
import unittest
from unittest.mock import patch

from tools.cargo_feedback import check, feedback


class CargoFeedback(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / "lib.rs").touch()
        self.binary = self.root / "flatcode"

    def report(self, output):
        return feedback(self.binary, self.root, CompletedProcess([], 101, output))

    @patch("tools.cargo_feedback.subprocess.run")
    def test_compiler_help_and_first_direct_test_travel_together(self, run):
        diagnostic = json.dumps(dict(reason="compiler-message", message=dict(
            level="error", rendered="missing lifetime\nhelp: borrow the input",
            spans=[dict(is_primary=True, file_name="lib.rs", line_start=3)],
        )))
        run.side_effect = [
            CompletedProcess([], 0, "fn assign()\nPossible dependencies by syntax: 0\n"
                             "Possible callers by syntax: 0\nTest declarations: 2\n"
                             "- full lib.rs:9 | possible direct reference | application\n"
                             "- empty lib.rs:12 | possible direct reference | application"),
            CompletedProcess([], 0, "#[test]\nfn full() {}"),
        ]
        brief = self.report(diagnostic)
        self.assertIn("borrow the input", brief)
        self.assertIn("fn full()", brief)
        self.assertNotIn("empty", brief)
        self.assertEqual([c.args[0][-1] for c in run.call_args_list], ["lib.rs:3", "lib.rs:9"])

    @patch("tools.cargo_feedback.subprocess.run")
    def test_panic_locates_the_test_and_a_possible_dependency(self, run):
        run.side_effect = [
            CompletedProcess([], 0, "#[test]\nfn zones() {}\nPossible dependencies by syntax: 1\n"
                             "- parse_zone lib.rs:2\nPossible callers by syntax: 0"),
            CompletedProcess([], 0, "fn parse_zone() {}"),
        ]
        brief = self.report("---- tests::zones stdout ----\nthread panicked at lib.rs:17:2:\nwrong zone\nfailures:\n")
        self.assertIn("wrong zone", brief)
        self.assertIn("fn parse_zone()", brief)
        self.assertIn("fn zones()", brief)

    @patch("tools.cargo_feedback.subprocess.run")
    def test_untrusted_external_paths_never_trigger_lookups(self, run):
        for path in ("../lib.rs", "/tmp/lib.rs", "--help.rs"):
            brief = self.report(f"---- x stdout ----\npanicked at {path}:5:6:\nfailed")
            self.assertIn("failed", brief)
        run.assert_not_called()

    @patch("tools.cargo_feedback.subprocess.run")
    def test_check_preserves_failure_and_never_selects_a_subset(self, run):
        run.return_value = CompletedProcess([], 101, "error: lock file needs updating")
        result = check(self.root, "clippy")
        self.assertEqual(result.returncode, 101)
        self.assertEqual(feedback(self.binary, self.root, result), result.stdout)
        self.assertEqual(run.call_args.args[0][-4:], ["--all-targets", "--", "-D", "warnings"])
        check(self.root, "test")
        self.assertEqual(run.call_args.args[0], ["cargo", "test", "--locked", "--offline", "--message-format=json"])
        with self.assertRaises(ValueError):
            check(self.root, "test --lib")

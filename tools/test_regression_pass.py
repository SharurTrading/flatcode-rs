"""Test generation, human approval and execution are separate steps."""

from pathlib import Path
import subprocess
import unittest
from unittest.mock import Mock, patch

if __package__:
    from . import regression_pass as workflow
else:
    import regression_pass as workflow


class RegressionPassTests(unittest.TestCase):
    def setUp(self):
        self.view = workflow.RegressionView(
            Path("flatcode"), Path("app"), "src/orders.rs", None, "private-version", "test existing"
        )
        self.check = self.enterContext(
            patch.object(workflow, "checked_proposal", side_effect=lambda view, path, proposal: proposal)
        )
        self.generate = Mock(return_value="```rust\n#[test] fn overflow() { assert_eq!(limit(3), 2); }\n```")
        self.approve = Mock(return_value=True)
        self.inspect = self.enterContext(patch.object(workflow, "inspect_tests", return_value=self.view))
        self.apply = self.enterContext(patch.object(workflow.RegressionView, "apply_approved"))

    def propose(self):
        return workflow.run_regression_pass(
            self.view.binary, self.view.root, self.view.path, "Cap at two", "limit(n: usize) -> usize",
            generate=self.generate, approve=self.approve,
        )

    def test_worker_sees_only_rules_and_interface_and_review_binds_formatted_proposal(self):
        with patch.object(workflow, "_verify", return_value=("orders::tests::overflow",)):
            self.assertEqual(self.propose(), ("orders::tests::overflow",))
        prompt, = self.generate.call_args.args
        for public in ["Cap at two", "limit(n: usize)", "two distinct items"]:
            self.assertIn(public, prompt)
        for private in ["private-version", "existing", "orders.rs"]:
            self.assertNotIn(private, prompt)
        reviewed, source = self.approve.call_args.args
        self.assertIs(reviewed, self.view)
        self.assertTrue(source.startswith("    #[test]\n    fn overflow()"))
        self.apply.assert_called_once_with(source)

    def test_only_explicit_approval_can_write(self):
        self.approve.return_value = "yes"
        with self.assertRaises(PermissionError):
            self.propose()
        self.apply.assert_not_called()

    def test_stale_proposal_stops_before_cargo(self):
        self.apply.side_effect = subprocess.CalledProcessError(1, "flatcode")
        with patch.object(workflow, "_verify") as verify:
            with self.assertRaises(subprocess.CalledProcessError):
                self.propose()
            verify.assert_not_called()

    def test_green_cargo_exit_cannot_hide_a_missing_test_or_wrong_module(self):
        self.inspect.return_value = Mock(context="test existing\ntest overflow\n")
        with patch.object(subprocess, "run") as run:
            run.return_value.stdout = "test other::tests::overflow ... ok\n"
            with self.assertRaisesRegex(ValueError, "orders::tests::overflow"):
                workflow._verify(self.view)
            run.return_value.stdout = "test orders::tests::overflow ... ok\n"
            self.assertEqual(workflow._verify(self.view), ("orders::tests::overflow",))
            run.side_effect = subprocess.CalledProcessError(1, "cargo")
            with self.assertRaises(subprocess.CalledProcessError):
                workflow._verify(self.view)

    def test_standalone_tests_keep_their_module_name(self):
        view = workflow.RegressionView(Path("flatcode"), Path("app"), "src/orders/tests.rs", None, "v", "")
        self.inspect.return_value = Mock(context="test overflow\n")
        with patch.object(subprocess, "run") as run:
            run.return_value.stdout = "test orders::tests::overflow ... ok\n"
            self.assertEqual(workflow._verify(view), ("orders::tests::overflow",))

    def test_missing_rules_or_interface_never_start_generation(self):
        for rules, interface in [("", "limit(n)"), ("Cap at two", " ")]:
            with self.assertRaises(ValueError):
                workflow.run_regression_pass(
                    self.view.binary, self.view.root, self.view.path, rules, interface,
                    generate=self.generate, approve=self.approve,
                )
        self.generate.assert_not_called()
        self.apply.assert_not_called()

    def test_fixture_repair_is_reviewed_before_application(self):
        self.check.side_effect = lambda view, path, proposal: proposal.replace("limit(3)", "limit(3.clone())")
        self.approve.side_effect = [True, False]
        with self.assertRaises(PermissionError):
            self.propose()
        self.assertEqual(self.approve.call_count, 2)
        self.apply.assert_not_called()

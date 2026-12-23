"""A model may propose an operation but cannot supply its own approval."""

import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from .tool_guard import build_context, inspect_change, inspect_function, inspect_tests, run_proposal
else:
    from tool_guard import build_context, inspect_change, inspect_function, inspect_tests, run_proposal


class WorkerApprovals(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.workspace = Path(temporary.name).resolve() / "project"
        self.workspace.mkdir()
        self.binary = self.workspace / "flatcode"
        self.binary.touch()
        self.launch = self.enterContext(patch.object(subprocess, "run"))

    def test_integrator_retains_the_original_function_and_version(self):
        self.launch.return_value.stdout = "first-version\nfn seat() {}\n"
        view = inspect_function(self.binary, self.workspace, "seat")
        self.assertEqual(view.source, "fn seat() {}\n")
        view.apply_approved_body("{\n    admit();\n}")
        self.assertEqual(self.launch.call_args.args[0], [self.binary, "edit", "seat", "first-version"])
        self.assertEqual(self.launch.call_args.kwargs["input"], "{\n    admit();\n}")
        self.assertEqual(self.launch.call_args.kwargs["cwd"], self.workspace)
        self.assertTrue(self.launch.call_args.kwargs["check"])

    def test_known_function_repair_skips_navigation_and_keeps_diagnostics(self):
        self.launch.side_effect = [
            subprocess.CompletedProcess([], 0, stdout="version-id\nfn credit() {}"),
            subprocess.CompletedProcess([], 0, stdout="tests/fees.rs:7 boundary"),
        ]
        view = inspect_function(self.binary, self.workspace, "credit")
        prompt = view.repair_prompt("Fix rounding", diagnostic="expected &Fee, got &&Fee")
        calls = [call.args[0][1:] for call in self.launch.call_args_list]
        self.assertEqual(calls, [["edit", "credit"], ["tests", "credit"]])
        for expected in ["Fix rounding", "fn credit()", "boundary", "expected &Fee, got &&Fee"]:
            self.assertIn(expected, prompt)
        self.assertNotIn("version-id", prompt)

    def test_regression_request_keeps_the_business_rule_separate_from_body_edits(self):
        self.launch.side_effect = [
            subprocess.CompletedProcess([], 0, stdout="version-id\nfn discount() {}"),
            subprocess.CompletedProcess([], 0, stdout="tests/rates.rs:12"),
        ]
        view = inspect_function(self.binary, self.workspace, "discount")
        prompt = view.regression_prompt("Only members get a discount.")
        self.assertIn("Only members", prompt)
        self.assertIn("tests/rates.rs:12", prompt)
        self.assertIn("additional named regression tests", prompt)
        self.assertIn("beyond any cap", prompt)
        self.assertNotIn("version-id", prompt)
        self.assertNotIn("braced body", prompt)

    def test_change_uses_one_lookup_and_keeps_both_versions_out_of_the_prompt(self):
        path = "src/seats/tests.rs"
        self.launch.return_value.stdout = (
            "code-version suite-version\nconst MAX: u32 = 9;\nfn seat() {}\n"
            f"Tests in {path}:\nfn event() -> Event\ntest sold_out\n"
        )
        change = inspect_change(self.binary, self.workspace, "seat", path)
        prompt = change.prompt("Reserve the last accessible seat.")
        self.assertEqual(self.launch.call_args.args[0], [self.binary, "edit", "seat", "--tests", path])
        self.assertEqual(self.launch.call_count, 1)
        self.assertNotIn("version", prompt)
        for part in ["const MAX", "fn event()", "test sold_out", "=== body ===", "=== tests ==="]:
            self.assertIn(part, prompt)
        change.function.apply_approved_body("{ reserve(); }")
        self.assertEqual(self.launch.call_args.args[0][-2:], ["seat", "code-version"])
        addition = "#[test] fn accessible_seat() { assert!(reserve()); }"
        change.tests.apply_approved(addition)
        self.assertEqual(
            self.launch.call_args.args[0],
            [self.binary, "edit-tests", path, "--apply", "suite-version"],
        )
        self.assertEqual(self.launch.call_args.kwargs["input"], addition)

    def test_test_repair_uses_the_named_case_and_diagnostic_only(self):
        path = "src/seats/tests.rs"
        self.launch.return_value.stdout = "bound-version\n#[test] fn sold_out() {}"
        case = inspect_tests(self.binary, self.workspace, path, "sold_out")
        prompt = case.prompt("Reject overflow", diagnostic="expected 9")
        self.assertIn("expected 9", prompt)
        self.assertNotIn("bound-version", prompt)
        case.apply_approved("{ assert!(full()); }")
        self.assertEqual(
            self.launch.call_args.args[0],
            [self.binary, "edit-tests", path, "sold_out", "--apply", "bound-version"],
        )
        with self.assertRaises(ValueError):
            inspect_tests(self.binary, self.workspace, path, "")

    def test_initial_build_reads_only_requested_bindings_once(self):
        plan = self.workspace / "plan.toml"
        plan.touch()
        self.launch.side_effect = [
            subprocess.CompletedProcess([], 0, stdout=text)
            for text in ["src/seats.rs", "struct Event", "available(id)"]
        ]
        brief = build_context(self.binary, plan, "seats", ("Event", "available", "Event"))
        self.assertIn("src/seats.rs\nstruct Event\navailable(id)", brief)
        self.assertEqual(
            [c.args[0][1:] for c in self.launch.call_args_list],
            [[op, name, "--plan", str(plan)] for op, name in [
                ("task", "module.seats"), ("show", "Event"), ("show", "available")
            ]],
        )

    def test_preview_cannot_become_a_write(self):
        write = "flatcode apply blueprint.toml --out sky_app"
        preview = write + " --preview"
        for approval in (None, tuple(shlex.split(preview))):
            with self.assertRaises(PermissionError):
                run_proposal(self.binary, self.workspace, write, approved=approval)
        self.launch.assert_not_called()
        run_proposal(self.binary, self.workspace, preview)
        self.assertEqual(self.launch.call_args.args[0][-1], "--preview")

    def test_only_the_exact_approved_file_and_feature_can_be_written(self):
        approved = ("flatcode", "get", "bounded queue", "--out", "src/work queue.rs")
        for command in (
            "flatcode get 'bounded queue' --out src/main.rs",
            "flatcode get 'priority queue' --out 'src/work queue.rs'",
            "flatcode get 'bounded queue' --out src/work queue.rs",
        ):
            with self.assertRaises(PermissionError):
                run_proposal(self.binary, self.workspace, command, approved=approved)
        self.launch.assert_not_called()
        run_proposal(self.binary, self.workspace, shlex.join(approved), approved=approved)
        self.assertEqual(self.launch.call_args.args[0], [self.binary, *approved[1:]])
        self.assertFalse(self.launch.call_args.kwargs.get("shell"))
        self.assertEqual(self.launch.call_args.kwargs["stdin"], subprocess.DEVNULL)

    def test_project_checks_and_file_exports_also_require_approval(self):
        for command in (
            "cargo test --locked",
            "cargo fmt --all --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "flatcode get 'bounded queue' --out src/buffer.rs",
        ):
            with self.subTest(command=command), self.assertRaises(PermissionError):
                run_proposal(self.binary, self.workspace, command)
        self.launch.assert_not_called()

    def test_unrecognized_requests_are_rejected_even_with_approval(self):
        (self.workspace / "outside").symlink_to(self.workspace.parent)
        for command in (
            "flatcode task --plan ../other.toml",
            "flatcode show --plan /other.toml",
            "flatcode apply blueprint.toml --out outside/app",
            "flatcode apply blueprint.toml --out app --reuse",
            "cargo run",
            "flatcode task && flatcode apply blueprint.toml --out app",
            "flatcode show\nflatcode task",
            "flatcode get --out",
            "flatcode show 'unclosed",
            "",
        ):
            with self.subTest(command=command), self.assertRaises(PermissionError):
                run_proposal(self.binary, self.workspace, command, approved=tuple(command.split()))
        self.launch.assert_not_called()

    def test_inspection_needs_no_write_grant(self):
        for command in (
            "flatcode task policy.booking --plan 'plans/v2 draft.toml'",
            "flatcode show",
            "flatcode get 'bounded queue'",
            "flatcode apply --capabilities",
            "flatcode apply --help",
            "flatcode --version",
        ):
            run_proposal(self.binary, self.workspace, command)
            self.assertEqual(self.launch.call_args.args[0], [self.binary, *shlex.split(command)[1:]])

    def test_native_maintenance_queries_are_read_only(self):
        for command in (
            "flatcode map",
            "flatcode find 'invoice total'",
            "flatcode show policy.valid_invoice",
            "flatcode impact invoice_total",
            "flatcode issues",
            "flatcode read src/invoices.rs:42",
            "flatcode read src/invoices.rs:42 policy.valid_invoice 'tests/old invoices.rs'",
            "flatcode context invoice_total",
            "flatcode trace service.active_invoices",
            "flatcode tests invoice_total",
            "flatcode evidence module.invoices",
            "flatcode changes",
            "flatcode diagnose 'src/invoices.rs:42:7: error[E0308]: mismatched types'",
        ):
            with self.subTest(command=command):
                run_proposal(self.binary, self.workspace, command)
                self.assertEqual(self.launch.call_args.args[0], [self.binary, *shlex.split(command)[1:]])
                self.assertFalse(self.launch.call_args.kwargs.get("shell"))

    def test_maintenance_queries_cannot_enable_writes_or_checks(self):
        for command in (
            "flatcode edit seat first-version",
            "flatcode edit-tests src/seats/tests.rs --apply version",
            "flatcode edit-tests src/seats/tests.rs sold_out --apply version",
            "flatcode read",
            "flatcode read ' '",
            "flatcode read foo ''",
            "flatcode read foo --",
            "flatcode read foo --run",
            "flatcode read foo --out file",
            "flatcode context foo --run",
            "flatcode trace --execute",
            "flatcode tests foo --run",
            "flatcode tests foo --filter",
            "flatcode evidence foo --verify",
            "flatcode changes --apply",
            "flatcode diagnose src/main.rs:1:1 error",
            "flatcode diagnose 'src/main.rs:1:1: error' && cargo test --locked",
            "flatcode diagnose 'error\nnext line'",
            "flatcode verify blueprint.toml --out app",
        ):
            with self.subTest(command=command), self.assertRaises(PermissionError):
                run_proposal(self.binary, self.workspace, command, approved=tuple(command.split()))
        self.launch.assert_not_called()

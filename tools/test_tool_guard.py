"""A model may propose an operation but cannot supply its own approval."""

import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

if __package__:
    from .tool_guard import (
        build_context, inspect_change, inspect_failed_test, inspect_function,
        inspect_tests, lookup_request, repair_failed_test, run_proposal, split_change,
    )
else:
    from tool_guard import (
        build_context, inspect_change, inspect_failed_test, inspect_function,
        inspect_tests, lookup_request, repair_failed_test, run_proposal, split_change,
    )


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

    def test_failure_can_focus_only_one_case_in_the_selected_suite(self):
        output = "failures:\n---- accounts::tests::large_charge stdout ----\n"
        path = "src/accounts/tests.rs"
        for other, report in [
            (path, output * 2), (path, "compiler error"), ("src/dispatch/tests.rs", output),
            ("tests/independent.rs", output), (path, output.replace("large_charge", "--apply")),
        ]:
            with self.subTest(other=other, report=report), self.assertRaises(ValueError):
                inspect_failed_test(self.binary, self.workspace, other, report)
        self.launch.assert_not_called()
        self.launch.return_value.stdout = "v1\n#[test] fn large_charge() {}"
        view = inspect_failed_test(self.binary, self.workspace, path, output)
        self.assertEqual(view.name, "large_charge")
        self.launch.assert_called_once()
        self.assertEqual(self.launch.call_args.args[0], [self.binary, "edit-tests", path, "large_charge"])

    def test_repair_shows_only_the_failure_and_propagates_the_full_recheck(self):
        path = "src/accounts/tests.rs"
        failure = subprocess.CompletedProcess([], 101, stdout=(
            "other_suite ... ok\n---- accounts::tests::large_charge stdout ----\n"
            "assertion failed\nfailures:\n    accounts::tests::large_charge\n"
            "test result: FAILED. 7 passed; 1 failed; 0 ignored;"
        ))
        self.launch.return_value.stdout = "private-version\n#[test] fn large_charge() {}"
        body = "{ assert_eq!(charge(11), 2); }"
        propose = Mock(return_value=f"```rust\n#[test]\nfn large_charge() {body}\n```")
        approve = Mock(return_value=True)
        recheck = Mock(return_value=subprocess.CompletedProcess([], 101, stdout="another failure"))
        result = repair_failed_test(
            self.binary, self.workspace, path, "One charge per started pack", failure,
            propose=propose, approve=approve, recheck=recheck,
        )
        prompt = propose.call_args.args[0]
        for part in ["started pack", "assertion failed", "large_charge"]:
            self.assertIn(part, prompt)
        for part in ["private-version", "other_suite"]:
            self.assertNotIn(part, prompt)
        view, proposed = approve.call_args.args
        self.assertEqual((view.path, view.name, proposed), (path, "large_charge", body))
        self.assertEqual(self.launch.call_args.args[0][-3:], ["large_charge", "--apply", "private-version"])
        self.assertEqual(self.launch.call_args.kwargs["input"], f"#[test]\nfn large_charge() {body}")
        recheck.assert_called_once_with()
        self.assertIs(result, recheck.return_value)

    def test_paired_edits_allow_fenced_sections_and_preserve_the_signature_for_rust(self):
        function = "pub fn seats() -> u64 { 0 }"
        tests = "#[test] fn empty() { assert_eq!(seats(), 0); }"
        reply = f"=== body ===\n```rust\n{function}\n```\n=== tests ===\n```rs\n{tests}\n```"
        self.assertEqual(split_change(reply), (function, tests))
        with self.assertRaises(ValueError):
            split_change(reply.replace("```rs", "```text"))
        self.launch.assert_not_called()

    def test_ambiguous_failure_refusal_and_stale_edit_never_trigger_a_recheck(self):
        self.launch.return_value.stdout = "version\n#[test] fn price() {}"
        output = "---- accounts::tests::price stdout ----\ntest result: FAILED. 3 passed; 1 failed;"
        propose = Mock(return_value="{ assert_eq!(price(1), 1); }")
        recheck = Mock()
        def repair(report, decision):
            repair_failed_test(
                self.binary, self.workspace, "src/accounts/tests.rs", "One per pack",
                subprocess.CompletedProcess([], 101, stdout=report),
                propose=propose, approve=lambda *_: decision, recheck=recheck,
            )
        with self.assertRaises(ValueError):
            repair(output.replace("1 failed", "2 failed"), True)
        propose.assert_not_called()
        with self.assertRaises(PermissionError):
            repair(output, False)
        propose.return_value = "The implementation is wrong."
        with self.assertRaises(ValueError):
            repair(output, True)
        for invalid in ["#[test] fn other() { check(); }", "#[ignore] #[test] fn price() { check(); }"]:
            propose.return_value = invalid
            with self.assertRaises(ValueError):
                repair(output, True)
        self.assertEqual(self.launch.call_count, 4)
        propose.return_value = "{ assert_eq!(price(1), 1); }"
        self.launch.side_effect = [self.launch.return_value, subprocess.CalledProcessError(1, "edit-tests")]
        with self.assertRaises(subprocess.CalledProcessError):
            repair(output, True)
        recheck.assert_not_called()

    def test_initial_build_reads_only_requested_bindings_once(self):
        plan = self.workspace / "plan.toml"
        plan.write_text('project="venue-app"')
        self.launch.side_effect = [
            subprocess.CompletedProcess([], 0, stdout=text)
            for text in ["src/seats.rs", "use venue_app::domain::Event;", "venue_app::services::available(id)\nstd::time::Duration"]
        ]
        brief = build_context(self.binary, plan, "seats", ("Event", "available", "Event"))
        self.assertNotIn(".copied()", brief)
        self.assertIn("src/seats.rs\nuse crate::domain::Event;\ncrate::services::available(id)\nstd::time::Duration", brief)
        self.assertEqual(
            [c.args[0][1:] for c in self.launch.call_args_list],
            [[op, name, "--plan", str(plan)] for op, name in [
                ("task", "module.seats"), ("show", "Event"), ("show", "available")
            ]],
        )

    def test_handoff_supplies_only_relevant_record_imports_and_the_binary_path(self):
        plan = self.workspace / "plan.toml"
        plan.write_text('project="art-fair"\n[records.Exhibitor]\nid="u64"\n[records.Booth]\nid="u64"')
        self.launch.return_value.stdout = "art_fair::services::current(&[Exhibitor])"
        brief = build_context(self.binary, plan, "billing", ("current",))
        self.assertIn("use crate::domain::Exhibitor;", brief)
        self.assertNotIn("Booth", brief)
        self.assertIn("use art_fair::billing;", brief)
        self.assertIn("#[cfg(test)] mod tests;", brief)

    def test_step_named_like_workflow_gets_a_qualified_lookup(self):
        plan = self.workspace / "plan.toml"
        plan.write_text('project="fair"\n[workflows.current.steps.current]\npattern="latest"')
        self.launch.return_value.stdout = "fair::services::current"
        brief = build_context(self.binary, plan, "billing", ("current", "workflow.current"))
        self.assertIn("crate::services::current", brief)
        self.assertEqual([c.args[0][2] for c in self.launch.call_args_list],
                         ["module.billing", "service.current", "workflow.current"])

    def test_eligibility_import_uses_the_public_reexport_only_once(self):
        plan = self.workspace / "plan.toml"
        plan.write_text('project="stageworks"')
        self.launch.side_effect = [
            subprocess.CompletedProcess([], 0, stdout=text)
            for text in [
                "src/production.rs",
                "stageworks::services::latest | BTreeMap<u64, &Job>",
                "stageworks::services::waves | edit src/policies/active.rs (&Job) -> bool",
                "stageworks::services::scheduled | edit src/policies/active.rs",
            ]
        ]
        brief = build_context(self.binary, plan, "production", ("latest", "waves", "scheduled"))
        self.assertIn("map.values().copied()", brief)
        self.assertIn("&[Record]", brief)
        self.assertEqual(brief.count("use crate::policies::active;"), 1)

    def test_proposals_are_parsed_without_executing_them(self):
        self.assertEqual(lookup_request('Need imports.\n```json\n{"tool":"read","arg":"src/lib.rs"}\n```'),
                         ("read", "src/lib.rs"))
        self.assertEqual(lookup_request('{"tool":"grep","arg":"{ seats }"}'), ("grep", "{ seats }"))
        tests = "#[test] fn empty() { assert_eq!(seats(), 0); }"
        self.assertEqual(split_change(f"=== body ===\r\n{{ 0 }}\r\n=== tests ===\r\n{tests}"),
                         ("{ 0 }", tests))
        self.launch.assert_not_called()

    def test_bare_paths_must_match_an_allowed_source_exactly(self):
        path = "src/services.rs"
        self.assertEqual(lookup_request(path + "\n", readable={path}), ("read", path))
        for answer in ["src", "src/../src/services.rs", "src/other.rs", "read " + path]:
            with self.subTest(answer=answer), self.assertRaises(ValueError):
                lookup_request(answer, readable={path})
        self.launch.assert_not_called()

    def test_ambiguous_or_mutating_proposals_are_rejected(self):
        for answer in ['{"tool":"read","arg":"x","arg":"y"}', '{"tool":"edit","arg":"x"}',
                       '{"tool":"grep","arg":" "}', '{"tool":"read","arg":1}',
                       '{"tool":"read","arg":"x","approved":true}', '{"tool":"read","arg":"x"} {}']:
            with self.subTest(answer=answer), self.assertRaises(ValueError):
                lookup_request(answer)
        valid = "=== body ===\n{}\n=== tests ===\n#[test] fn check() {}"
        for answer in [valid + "\n" + valid, "extra\n" + valid, valid.replace("{}", "x"),
                       "=== body ===\n{}\n=== tests ===", "=== tests ===\nt\n=== body ===\n{}"]:
            with self.subTest(answer=answer), self.assertRaises(ValueError):
                split_change(answer)
        self.launch.assert_not_called()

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

"""Only narrowly scoped, unambiguous Cargo edits can change a proposal."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

if __package__:
    from . import cargo_repair as repair
else:
    import cargo_repair as repair

PATH = "src/pay.rs"
PREFIX = "// café\n".encode()
BODY = b"{ (days + 1) / 2 }"
ROUND = "clippy::manual_div_ceil"
FIXED = "{ days.div_ceil(2) }"


def message(code=ROUND, replacement="days.div_ceil(2)", **overrides):
    span = dict(
        file_name=PATH,
        byte_start=len(PREFIX) + 2,
        byte_end=len(PREFIX) + len(BODY) - 2,
        suggestion_applicability="MachineApplicable",
        suggested_replacement=replacement,
    )
    span.update(overrides)
    diagnostic = dict(level="error", code={"code": code}, children=[{"spans": [span]}])
    return json.dumps(dict(reason="compiler-message", message=diagnostic))


def attempt(log, tests=False):
    return repair._repair(log, PATH, PREFIX + BODY, len(PREFIX), len(PREFIX + BODY), tests=tests)


class CargoRepairTests(unittest.TestCase):
    def test_byte_offsets_and_duplicate_target_diagnostics(self):
        self.assertEqual(attempt(message() + "\n" + message()), FIXED)

    def test_unapproved_locations_codes_and_suppressions_are_ignored(self):
        for log in [
            message(file_name="tests/acceptance.rs"),
            message(byte_start=0),
            message(byte_end=999),
            message(suggestion_applicability="MaybeIncorrect"),
            message(expansion={"macro_decl_name": "foo!"}),
            message("unknown"),
            message(replacement="#[allow(unused)]"),
        ]:
            self.assertEqual(attempt(log), BODY.decode())
        self.assertEqual(attempt(message(), tests=True), BODY.decode())

    def test_clone_is_only_an_insertion_in_new_tests(self):
        index = len(PREFIX) + 7
        log = message("E0382", ".clone()", byte_start=index, byte_end=index)
        self.assertEqual(attempt(log), BODY.decode())
        self.assertEqual(attempt(log, tests=True), "{ (days.clone() + 1) / 2 }")
        self.assertEqual(attempt(message("E0382", ".clone()"), tests=True), BODY.decode())

    def test_overlapping_suggestions_fail_closed(self):
        with self.assertRaisesRegex(ValueError, "conflicting"):
            attempt(message() + "\n" + message(replacement="days.div_ceil(3)"))

    def test_named_test_repair_cannot_change_an_existing_assertion(self):
        view = repair.RegressionView(Path("flatcode"), Path("app"), PATH, "original", "version", "")
        with self.assertRaisesRegex(ValueError, "only new"):
            repair.checked_proposal(view, PATH, "{ assert!(true); }")

    def test_repaired_body_must_pass_clippy_and_tests_without_touching_original(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            file = root / PATH
            file.write_bytes(PREFIX + b"{ todo!() }")
            view = repair.FunctionView(Path("flatcode"), root, "pay", "version", "")

            def stage(target, source):
                (target.root / PATH).write_bytes(PREFIX + source.encode())

            fail = subprocess.CompletedProcess([], 101, message())
            green = subprocess.CompletedProcess([], 0, "")
            with (
                patch.object(repair.FunctionView, "apply_approved_body", stage),
                patch.object(repair, "check") as check,
            ):
                for outcomes in [[fail, fail], [fail, green, fail]]:
                    check.side_effect = outcomes
                    with self.assertRaises(subprocess.CalledProcessError):
                        repair.checked_proposal(view, PATH, BODY.decode())
                check.reset_mock()
                check.side_effect = [fail, green, green]
                self.assertEqual(repair.checked_proposal(view, PATH, BODY.decode()), FIXED)
                self.assertEqual(
                    [call.args[1] for call in check.call_args_list], ["clippy", "clippy", "test"]
                )
            self.assertEqual(file.read_bytes(), PREFIX + b"{ todo!() }")

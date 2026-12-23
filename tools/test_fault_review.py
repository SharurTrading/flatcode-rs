"""Ensure project evidence stays distinct from independent mutation witnesses."""

import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from .fault_review import compare
else:
    from fault_review import compare


def suite(target, failed=False):
    status = "FAILED" if failed else "ok"
    return (
        f"     Running {target} (target/debug/example)\n"
        f"running 1 test\ntest threshold ... {status}\n"
        f"test result: {status}. {int(not failed)} passed; {int(failed)} failed; "
        "0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
    )


LIB = "unittests src/lib.rs"
CHECK = "tests/check.rs"
CLEAN = suite(LIB) + suite(CHECK)
DETECTED = suite(LIB, True) + suite(CHECK, True)


def score(changed, baseline=CLEAN, code=0):
    outcomes = [
        subprocess.CompletedProcess([], code, baseline),
        subprocess.CompletedProcess([], 101, changed),
    ]
    with patch("subprocess.run", side_effect=outcomes):
        return compare(Path("clean"), Path("changed"), {"src/lib.rs": 1, CHECK: 1}, {CHECK})


class FaultReview(unittest.TestCase):
    def test_independent_failure_alone_is_a_project_miss(self):
        result = score(suite(LIB) + suite(CHECK, True))
        self.assertEqual(result.project, ())
        self.assertEqual(result.witnesses, ("tests/check.rs::threshold",))

    def test_same_test_name_in_different_targets_is_unambiguous(self):
        self.assertEqual(score(DETECTED).project, ("src/lib.rs::threshold",))

    def test_fault_must_be_observable_independently(self):
        with self.assertRaisesRegex(ValueError, "no independent witness"):
            score(suite(LIB, True) + suite(CHECK))

    def test_red_baseline_invalidates_comparison(self):
        with self.assertRaises(ValueError):
            score(DETECTED, DETECTED, 101)

    def test_incomplete_or_changed_suites_are_never_scored(self):
        for log in [
            "error: could not compile",
            suite(CHECK, True),
            DETECTED.replace("threshold", "new_case"),
            DETECTED.replace("0 filtered", "1 filtered"),
            DETECTED.replace("0 ignored", "1 ignored"),
            DETECTED.replace("1 failed", "2 failed"),
            DETECTED.rsplit("test result:", 1)[0],
        ]:
            with self.subTest(log=log), self.assertRaises(ValueError):
                score(log)

"""Selection may reduce proposals, never the original tests or the evidence bar."""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

if __package__:
    from . import regression_selection as selection
else:
    import regression_selection as selection


def detection(*cases, witness="independent"):
    return selection.Detection(cases, (witness,))


class RegressionSelectionTests(unittest.TestCase):
    def test_prefers_one_case_covering_both_new_faults_and_keeps_uncovered_gaps_visible(self):
        before = {"fee": detection(), "cap": detection(), "order": detection(), "tie": detection("old")}
        after = {"fee": detection("a", "both"), "cap": detection("b", "both"),
                 "order": detection(), "tie": detection("old", "a")}
        self.assertEqual(selection.choose(before, after, {"a", "b", "both"}, set()),
                         (("both",), ("order",)))

    def test_required_cases_count_first_even_without_exclusive_detections(self):
        before = {"fee": detection()}
        after = {"fee": detection("a", "z")}
        names = {"a", "z", "contract"}
        self.assertEqual(selection.choose(before, after, names, {"contract", "z"}),
                         (("contract", "z"), ()))
        self.assertEqual(selection.choose(before, after, names, set()), (("a",), ()))

    def test_no_extra_case_when_originals_already_detect_every_fault(self):
        self.assertEqual(selection.choose({"fee": detection("old")}, {"fee": detection("old", "new")},
                                          {"new"}, set()), ((), ()))

    def test_changed_or_missing_evidence_invalidates_selection(self):
        before = {"fee": detection("old")}
        for after in [{}, {"fee": detection("new")}, {"fee": detection("old", witness="other")},
                      {"fee": detection("old", "unknown")}]:
            with self.assertRaises(ValueError):
                selection.choose(before, after, {"new"}, set())
        with self.assertRaises(ValueError):
            selection.choose(before, before, {"new"}, {"missing"})

    def test_fault_edits_are_independent_and_ambiguous_edits_are_rejected(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            file = root / "app.rs"
            file.write_text("one two two")
            seen = []
            with patch.object(selection, "compare", side_effect=lambda *_: seen.append(file.read_text())):
                selection._measure(root, root, "app.rs", {"a": ("one", "1"), "b": ("one", "2")}, {}, set())
                self.assertEqual(seen, ["1 two two", "2 two two"])
                with self.assertRaises(ValueError):
                    selection._measure(root, root, "app.rs", {"c": ("two", "3")}, {}, set())

    def test_lost_detection_on_replay_never_returns_a_recommendation(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            file = root / "src/app.rs"
            file.write_text("original")
            test = "#[test] fn cap() { check(); }"
            miss = {"cap": detection()}
            caught = {"cap": detection("src/lib.rs::tests::cap")}
            with (
                patch.object(selection, "inspect_tests", return_value=Mock()),
                patch.object(selection, "_verify", return_value=("tests::cap",)),
                patch.object(selection, "_measure", side_effect=[miss, caught, miss]),
                patch.object(selection.subprocess, "check_output", return_value=test),
                self.assertRaisesRegex(ValueError, "changed evidence"),
            ):
                selection.select_regressions(file, root, "src/app.rs", test, faults={"cap": ("a", "b")},
                                             counts={"src/lib.rs": 1, "tests/check.rs": 1},
                                             independent={"tests/check.rs"})
            self.assertEqual(file.read_text(), "original")

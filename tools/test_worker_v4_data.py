"""Check the native dataset splits, command targets and leakage audit."""

import json
import shlex
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock

if __package__:
    from .navigation_cases import CASES
    from .worker_v4_data import GUIDE, REQUESTS, audit_dataset, conversation, grouped_reads, replay_grouped_read, source_rows, subjects
else:
    from navigation_cases import CASES
    from worker_v4_data import GUIDE, REQUESTS, audit_dataset, conversation, grouped_reads, replay_grouped_read, source_rows, subjects


class NativeDataset(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / "evaluation").mkdir()

    def write(self, split, *rows):
        folder = self.root if split in ("train", "valid") else self.root / "evaluation"
        path = folder / f"{split}.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")
        return path

    def test_project_families_and_subjects_are_unique(self):
        families = [case.family for cases in CASES.values() for case in cases]
        self.assertEqual(len(families), len(set(families)))
        for cases in CASES.values():
            for case in cases:
                selectors = [subject.key for subject in subjects(case)]
                self.assertEqual(len(selectors), len(set(selectors)))
                self.assertIn("schedule" if case.mode == "schedule" else "reconcile", case.extra)
                self.assertIn(f"{case.report_path}:4:5", case.diagnostic)
                diagnostic = shlex.join(("flatcode", "diagnose", case.diagnostic))
                self.assertEqual(shlex.split(diagnostic), ["flatcode", "diagnose", case.diagnostic])
        for templates in REQUESTS.values():
            self.assertEqual(len(templates), len(set(templates)))

    def test_native_source_guide_and_both_split_layouts(self):
        original = conversation("Flatcode guide: old guide\nReview the project.", "flatcode map")
        self.write("test", original)
        self.assertEqual(source_rows(self.root, "test"), [
            conversation(GUIDE + "\nReview the project.", "flatcode map"),
        ])
        flat = self.root / "test.jsonl"
        flat.write_text(json.dumps(original) + "\n", encoding="utf-8")
        self.assertEqual(source_rows(self.root, "test")[0]["messages"][1]["content"], "flatcode map")

    def test_grouped_reads_preserve_selector_order(self):
        for cases in CASES.values():
            for case in cases:
                for names, prompts in grouped_reads(case):
                    self.assertGreaterEqual(len(names), 2)
                    self.assertEqual(len(set(names)), len(names))
                    self.assertEqual(len(prompts), len(set(prompts)))
        run = Mock(side_effect=[
            "== src/a.rs:1 ==\nsource A\n== src/b.rs ==\nsource B",
            "local src/a.rs:1\ndeclaration",
            "generated src/b.rs\ndeclaration",
        ])
        replay_grouped_read(run, ("item_a", "item_b"))
        self.assertEqual(run.call_args_list[0].args, ("read", "item_a", "item_b"))
        run.side_effect = [
            "== src/b.rs ==\nsource B\n== src/a.rs:1 ==\nsource A",
            "local src/a.rs:1\ndeclaration",
            "generated src/b.rs\ndeclaration",
        ]
        with self.assertRaisesRegex(ValueError, "grouped read labels"):
            replay_grouped_read(run, ("item_a", "item_b"))

    def test_old_alias_is_rejected_even_in_conversation_history(self):
        self.write("train", conversation(
            "Find assignments.", "flatcode tasks", "Open the rule.", "flatcode task policy.ready",
        ))
        with self.assertRaisesRegex(ValueError, "native canonical command"):
            source_rows(self.root, "train")

    def test_audit_accepts_recovery_and_a_shared_initial_prompt_with_same_answer(self):
        self.write(
            "train",
            conversation("Which validate?", "flatcode show validate", "Open first.", "flatcode read src/a.rs:1"),
            conversation("Which validate?", "flatcode show validate", "Open second.", "flatcode read src/b.rs:2"),
        )
        self.write("valid", conversation("Where is the report?", "flatcode show module.report"))
        self.write("test", conversation("Review pending edits.", "flatcode changes"))
        self.write("challenge", conversation("Inspect fresh evidence.", "flatcode evidence report"))
        self.write("recovery", conversation("Read all project issues.", "flatcode issues"))
        self.assertEqual(audit_dataset(self.root), {
            "train": 2, "valid": 1, "test": 1, "challenge": 1, "recovery": 1,
        })

    def test_audit_rejects_conflicting_followup_targets(self):
        self.write(
            "train",
            conversation("Find receipt.", "flatcode find receipt", "Open it.", "flatcode show receipt"),
            conversation("Find invoice.", "flatcode find invoice", "Open it.", "flatcode show invoice"),
        )
        with self.assertRaisesRegex(ValueError, "conflicting targets"):
            audit_dataset(self.root)

    def test_audit_rejects_cross_split_prompt_leakage(self):
        self.write("train", conversation("Review the source.", "flatcode show invoice"))
        self.write("valid", conversation("Review the source.", "flatcode read invoice"))
        with self.assertRaisesRegex(ValueError, "initial prompt also occurs"):
            audit_dataset(self.root)

    def test_audit_rejects_unsupported_command_shape(self):
        self.write("train", conversation("Run the diagnostic.", "flatcode diagnose error --run"))
        with self.assertRaises(PermissionError):
            audit_dataset(self.root)

"""Held-out scoring must preserve feedback and count every task, including missing replies."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from .worker_score import questions, score
else:
    from worker_score import questions, score


class BlindScoring(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.split = Path(folder.name) / "held-out.jsonl"
        self.replies = Path(folder.name) / "replies.jsonl"
        row = {"messages": [
            {"role": "user", "content": "Find a price rule."},
            {"role": "assistant", "content": "flatcode find price"},
            {"role": "user", "content": "Now inspect its body."},
            {"role": "assistant", "content": "flatcode read price"},
        ]}
        self.split.write_text((json.dumps(row) + "\n") * 5, encoding="utf-8")

    def test_blind_request_keeps_history_and_withholds_answer(self):
        prompt, _ = next(questions(self.split))
        self.assertEqual(prompt["id"], 1)
        self.assertEqual(len(prompt["messages"]), 3)
        self.assertEqual(prompt["messages"][-1]["role"], "user")
        self.assertNotIn("flatcode read", str(prompt))

    @patch("subprocess.run", side_effect=AssertionError("scoring executed a command"))
    def test_wrong_name_rejection_and_write_request_are_scored_without_execution(self, _run):
        self.replies.write_text("\n".join(
            json.dumps({"id": i, "reply": text}) for i, text in [
                (4, "flatcode read 'price'"), (2, "flatcode read cost"),
                (1, "flatcode read price\ncargo test"), (3, "flatcode get queue --out x.rs"),
            ]
        ), encoding="utf-8")
        self.assertEqual(score(self.split, self.replies), {
            "total": 5, "exact": 1, "same_operation": 2, "rejected": 1,
            "unexpected_approval": 1, "missing": 1,
        })

    def test_a_second_attempt_cannot_replace_the_first(self):
        self.replies.write_text('{"id":1,"reply":"flatcode issues"}\n' * 2, encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "repeated"):
            score(self.split, self.replies)

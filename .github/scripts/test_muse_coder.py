#!/usr/bin/env python3
"""Tests for tools/muse_coder.py against a fake model server."""

import importlib.util
import json
import sys
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.dont_write_bytecode = True
SOURCE = Path(__file__).resolve().parents[2] / "tools/muse_coder.py"
SPEC = importlib.util.spec_from_file_location("muse_coder", SOURCE)
muse = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(muse)


class FakeMuse(BaseHTTPRequestHandler):
    replies = []
    requests = []
    working = 0
    most_at_once = 0
    lock = threading.Lock()
    pause = 0

    def do_GET(self):
        self.answer({"status": "ok"})

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.requests.append(body["messages"])
        with self.lock:
            FakeMuse.working += 1
            FakeMuse.most_at_once = max(self.most_at_once, self.working)
        time.sleep(self.pause)
        with self.lock:
            FakeMuse.working -= 1
        text, finish = self.replies.pop(0)
        self.answer({"choices": [{"message": {"content": text}, "finish_reason": finish}],
                     "usage": {"prompt_tokens": 70, "completion_tokens": 9}})

    def answer(self, value):
        body = json.dumps(value).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


class AssignTests(unittest.TestCase):
    def setUp(self):
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), FakeMuse)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.project = Path(folder.name).resolve() / "app"
        self.project.mkdir()
        muse.PORT, muse.STATE = self.server.server_port, Path(folder.name) / "state"
        muse.LOG = Path(folder.name) / "logs/assignments.jsonl"
        muse.conversations.clear()
        muse.written.clear()
        FakeMuse.replies, FakeMuse.requests = [], []
        FakeMuse.most_at_once, FakeMuse.pause = 0, 0

    def assign(self, *assignments, **options):
        assignments = [{"feature": "stays", **assignment} for assignment in assignments]
        result = muse.call({"name": "assign", "arguments": {"project": str(self.project), "assignments": assignments, **options}})
        return result["content"][0]["text"], result["isError"]

    def logged(self):
        return [json.loads(line) for line in muse.LOG.read_text().splitlines()]

    def reply(self, text, finish="stop"):
        FakeMuse.replies.append((text, finish))

    def test_writes_the_assigned_file_and_returns_the_diff(self):
        (self.project / "a.rs").write_text("old\n")
        self.reply("<<<FILE a.rs\nnew\n>>>FILE\nNo questions.")
        text, failed = self.assign({"coder": "one", "task": "Change it", "write": ["a.rs"]})
        self.assertFalse(failed)
        self.assertEqual((self.project / "a.rs").read_text(), "new\n")
        for expected in ("-old", "+new", "No questions."):
            self.assertIn(expected, text)

    def test_refuses_a_file_that_was_not_assigned(self):
        self.reply("<<<FILE a.rs\nnew\n>>>FILE\n<<<FILE b.rs\nextra\n>>>FILE\n")
        text, failed = self.assign({"coder": "one", "task": "Change it", "write": ["a.rs"]})
        self.assertTrue(failed)
        self.assertIn("b.rs", text)
        self.assertEqual(list(self.project.iterdir()), [])

    def test_refuses_paths_outside_the_project(self):
        for name in ("../secret", "/etc/hosts", ".git/config"):
            for field in ("read", "write"):
                _, failed = self.assign({"coder": "one", "task": "Look", field: [name]})
                self.assertTrue(failed, (name, field))
        self.assertEqual(FakeMuse.requests, [])

    def test_refuses_two_coders_writing_one_file(self):
        text, failed = self.assign({"coder": "one", "task": "x", "write": ["a.rs"]},
                                   {"coder": "two", "task": "y", "write": ["./a.rs"]})
        self.assertTrue(failed)
        self.assertIn("same file", text)

    def test_reports_a_reply_that_was_cut_off(self):
        self.reply("<<<FILE a.rs\nhalf", "length")
        text, failed = self.assign({"coder": "one", "task": "x", "write": ["a.rs"]})
        self.assertTrue(failed)
        self.assertIn("smaller assignment", text)

    def test_keeps_a_coders_context_within_a_feature_and_clears_it_for_the_next(self):
        for text in ("first", "second", "third", "fourth"):
            self.reply(text)
        self.assign({"coder": "one", "feature": "stays", "task": "a"})
        self.assign({"coder": "one", "feature": "stays", "task": "b"})
        self.assign({"coder": "one", "feature": "fuel", "task": "c"})
        self.assign({"coder": "one", "feature": "stays", "task": "d"})
        self.assertEqual([len(messages) for messages in FakeMuse.requests], [1, 3, 1, 1])
        self.assertEqual([entry["feature"] for entry in self.logged()], ["stays", "stays", "fuel", "stays"])

    def test_coders_on_one_feature_do_not_see_each_others_context(self):
        for text in ("first", "second"):
            self.reply(text)
        self.assign({"coder": "one", "feature": "stays", "task": "secret plan"})
        self.assign({"coder": "two", "feature": "stays", "task": "b"})
        self.assertEqual(len(FakeMuse.requests[1]), 1)
        self.assertNotIn("secret plan", FakeMuse.requests[1][0]["content"])

    def test_two_coders_work_at_once_unless_the_architect_allows_more(self):
        FakeMuse.pause = 0.1
        work = [{"coder": name, "task": "x"} for name in ("one", "two", "three", "four")]
        for options, expected in (({}, 2), ({"at_once": 4}, 4), ({"at_once": 1}, 1)):
            FakeMuse.most_at_once = 0
            for _ in work:
                self.reply("done")
            _, failed = self.assign(*work, **options)
            self.assertFalse(failed)
            self.assertEqual(FakeMuse.most_at_once, expected, options)

    def test_every_coder_the_server_starts_with_gets_the_full_context(self):
        for coders in (1, 2, 4):
            settings = muse.settings(coders)
            self.assertEqual(settings[settings.index("-np") + 1], str(coders))
            self.assertEqual(settings[settings.index("-c") + 1], str(coders * muse.CODER_CONTEXT))

    def test_refuses_more_coders_than_the_limit(self):
        for wrong in (0, 5):
            text, failed = self.assign({"coder": "one", "task": "x"}, at_once=wrong)
            self.assertTrue(failed)
            self.assertIn("1 to 4", text)

    def test_one_failed_coder_does_not_hide_the_others(self):
        self.reply("same reply")
        self.reply("same reply")
        text, failed = self.assign({"coder": "one", "task": "a"}, {"coder": "two", "task": "b", "write": ["b.rs"]})
        self.assertFalse(failed)
        self.assertIn("one finished", text)
        self.assertIn("two failed", text)

    def test_logs_what_was_asked_and_what_changed(self):
        (self.project / "a.rs").write_text("old\n")
        self.reply("<<<FILE a.rs\nnew\n>>>FILE\nNo questions.")
        self.assign({"coder": "one", "task": "Change it", "write": ["a.rs"]})
        [entry] = self.logged()
        expected = {"project": str(self.project), "coder": "one", "turn": 1, "task": "Change it", "write": ["a.rs"],
                    "ok": True, "prompt_tokens": 70, "reply_tokens": 9, "architect_changes": ""}
        self.assertEqual({key: entry[key] for key in expected}, expected)
        self.assertIn("+new", entry["result"])
        self.assertEqual(muse.LOG.stat().st_mode & 0o777, 0o600)

    def test_logs_a_failure_with_its_reason_and_the_tokens_it_cost(self):
        self.reply("<<<FILE a.rs\nhalf", "length")
        self.assign({"coder": "one", "task": "x", "write": ["a.rs"]})
        [entry] = self.logged()
        self.assertFalse(entry["ok"])
        self.assertIn("smaller assignment", entry["result"])
        self.assertEqual(entry["reply_tokens"], 9)

    def test_logs_a_follow_up_with_what_the_architect_changed_in_between(self):
        for text in ("one", "two"):
            self.reply(f"<<<FILE a.rs\n{text}\n>>>FILE\n")
        self.assign({"coder": "one", "task": "Write it", "write": ["a.rs"]})
        (self.project / "a.rs").write_text("fixed by hand\n")
        self.assign({"coder": "one", "task": "error[E0308]: mismatched types", "write": ["a.rs"]})
        first, second = self.logged()
        self.assertEqual([first["turn"], second["turn"]], [1, 2])
        self.assertIn("+fixed by hand", second["architect_changes"])

    def test_a_log_that_cannot_be_written_does_not_lose_the_work(self):
        muse.LOG = self.project / "a.rs/assignments.jsonl"
        self.reply("<<<FILE a.rs\nnew\n>>>FILE\n")
        text, failed = self.assign({"coder": "one", "task": "Change it", "write": ["a.rs"]})
        self.assertFalse(failed)
        self.assertIn("not logged", text)
        self.assertEqual((self.project / "a.rs").read_text(), "new\n")


if __name__ == "__main__":
    unittest.main()

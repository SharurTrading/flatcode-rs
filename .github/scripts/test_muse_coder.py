#!/usr/bin/env python3
"""Tests for tools/muse_coder.py against a fake model server."""

import importlib.util
import json
import sys
import tempfile
import threading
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

    def do_GET(self):
        self.answer({"status": "ok"})

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.requests.append(body["messages"])
        text, finish = self.replies.pop(0)
        self.answer({"choices": [{"message": {"content": text}, "finish_reason": finish}]})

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
        muse.conversations.clear()
        FakeMuse.replies, FakeMuse.requests = [], []

    def assign(self, *assignments):
        result = muse.call({"name": "assign", "arguments": {"project": str(self.project), "assignments": assignments}})
        return result["content"][0]["text"], result["isError"]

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

    def test_remembers_a_coder_until_told_to_start_fresh(self):
        for text in ("first", "second", "third"):
            self.reply(text)
        self.assign({"coder": "one", "task": "a"})
        self.assign({"coder": "one", "task": "b"})
        self.assign({"coder": "one", "task": "c", "fresh": True})
        self.assertEqual([len(messages) for messages in FakeMuse.requests], [1, 3, 1])

    def test_one_failed_coder_does_not_hide_the_others(self):
        self.reply("same reply")
        self.reply("same reply")
        text, failed = self.assign({"coder": "one", "task": "a"}, {"coder": "two", "task": "b", "write": ["b.rs"]})
        self.assertFalse(failed)
        self.assertIn("one finished", text)
        self.assertIn("two failed", text)


if __name__ == "__main__":
    unittest.main()

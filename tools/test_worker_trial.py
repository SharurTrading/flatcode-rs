"""Exercise the worker protocol without launching a model or running generated shell text."""

import json
import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

if __package__:
    from .worker_data import translate, conversation
    from .worker_trial import engine_args, run_turn
else:
    from worker_data import translate, conversation
    from worker_trial import engine_args, run_turn


class WorkerProtocol(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.binary = self.root / "flatcode"
        self.binary.touch()
        self.launch = self.enterContext(patch.object(subprocess, "run"))
        self.launch.return_value = subprocess.CompletedProcess([], 0, "", "")

    def test_preview_is_read_only_even_when_paths_contain_spaces(self):
        preview = ("flatcode", "preview", "release plan.toml", "--out", "order app")
        run_turn(self.binary, self.root, shlex.join(preview))
        self.assertEqual(
            self.launch.call_args.args[0],
            [self.binary, "apply", "release plan.toml", "--out", "order app", "--preview"],
        )

    def test_project_lookups_never_authorize_execution_or_output_files(self):
        for command in ("flatcode map", "flatcode find 'cost per pack'", "flatcode show orders",
                        "flatcode impact orders", "flatcode issues"):
            run_turn(self.binary, self.root, command)
            self.assertEqual(self.launch.call_args.args[0], [self.binary, *shlex.split(command)[1:]])
        self.launch.reset_mock()
        for command in ("flatcode impact --run", "flatcode find price --out file", "flatcode map ..",
                        "flatcode issues --fix", "flatcode impact orders --run"):
            with self.assertRaises(PermissionError):
                run_turn(self.binary, self.root, command)
        self.launch.assert_not_called()

    def test_only_exact_generate_approval_can_write(self):
        command = "flatcode generate blueprint.toml --out app"
        for approved in (
            None,
            ("flatcode", "preview", "blueprint.toml", "--out", "app"),
            ("flatcode", "generate", "blueprint.toml", "--out", "other"),
        ):
            with self.assertRaises(PermissionError):
                run_turn(self.binary, self.root, command, approved=approved)
        self.launch.assert_not_called()
        run_turn(self.binary, self.root, command, approved=tuple(shlex.split(command)))
        self.assertEqual(
            self.launch.call_args.args[0], [self.binary, "apply", "blueprint.toml", "--out", "app"]
        )

    def test_incomplete_or_legacy_actions_do_not_fall_back_to_apply(self):
        for command in (
            "flatcode preview draft.toml",
            "flatcode apply draft.toml --out app",
            "flatcode generate draft.toml --out app --preview",
            "flatcode inspect\nflatcode tasks",
            "flatcode preview draft.toml --out ../app",
            "flatcode get queue --out src/lib.rs",
        ):
            with self.subTest(command=command), self.assertRaises(PermissionError):
                run_turn(self.binary, self.root, command)
        self.launch.assert_not_called()

    def test_ambiguity_offers_choices_without_running_a_second_command(self):
        self.launch.return_value = subprocess.CompletedProcess(
            [], 1, "", 'flatcode: ambiguous name "cost", use service.cost or workflow.cost\n'
        )
        reply = run_turn(self.binary, self.root, "flatcode inspect cost")
        self.assertEqual(reply.returncode, 1)
        self.assertEqual(
            json.loads(reply.stderr), {"error": "ambiguous", "choices": ["service.cost", "workflow.cost"]}
        )
        self.launch.assert_called_once()

    def test_revision_keeps_the_question_and_resolves_to_the_original_arguments(self):
        for answer in (
            "flatcode task",
            "flatcode show workflow.orders --plan 'plans/new file.toml'",
            "flatcode apply book.toml --out orders --preview",
            "flatcode apply book.toml --out orders",
            "flatcode apply --help",
            "flatcode get 'read exact'",
            "cargo test --locked",
        ):
            original = conversation("Which action?", answer)
            row = translate(original)
            self.assertEqual(row["messages"][0], original["messages"][0])
            translated = tuple(shlex.split(row["messages"][1]["content"]))
            self.assertEqual(engine_args(translated), tuple(shlex.split(answer)))

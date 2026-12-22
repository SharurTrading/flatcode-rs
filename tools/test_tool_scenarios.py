"""Verify scenario expansion keeps replayed arguments, plan scope and name selection."""

import shlex
import unittest
from collections import defaultdict

if __package__:
    from .tool_scenarios import scenarios
    from .tool_training import CASES, HANDOFFS, practice, project_rows
else:
    from tool_scenarios import scenarios
    from tool_training import CASES, HANDOFFS, practice, project_rows


class ScenarioExpansion(unittest.TestCase):
    def test_commands_stay_within_the_replay_and_preserve_paths(self):
        examples = [
            ("Inspect default", "flatcode show Item"),
            ("Read qualified", "flatcode show record.Item"),
            ("New assignments", "flatcode task --plan 'plans/design v2.toml'"),
            ("Which calls?", "flatcode show --plan 'plans/design v2.toml'"),
            ("Rule brief", "flatcode task policy.dispatch --plan 'plans/design v2.toml'"),
            ("Report brief", "flatcode task module.dispatch --plan 'plans/design v2.toml'"),
            ("One service", "flatcode show service.dispatch --plan 'plans/design v2.toml'"),
            ("Wrapper", "flatcode show workflow.dispatch --plan 'plans/design v2.toml'"),
            ("First plan", "flatcode apply blueprint.toml --out 'generated app' --preview"),
            ("Next plan", "flatcode apply 'plans/design v2.toml' --out 'generated app' --preview"),
            ("Proceed", "flatcode apply 'plans/design v2.toml' --out 'generated app'"),
            ("Retry", "flatcode get 'sorted ring' --out 'src/review copy/ring.rs'"),
            ("Print", "flatcode get 'sorted ring'"),
            ("Check", "cargo fmt --all --check"),
            ("Final comparison", "flatcode apply 'plans/design v2.toml' --out 'generated app' --preview"),
        ]
        rows = scenarios("example_workspace", examples, {"Item": "record"})
        self.assertEqual(rows, scenarios("example_workspace", examples, {"Item": "record"}))
        self.assertEqual(len(rows), len({prompt for prompt, _ in rows}))
        self.assertEqual({command for _, command in rows}, {command for _, command in examples})
        self.assertGreaterEqual(len(rows), 5 * len({command for _, command in examples}))
        by_command = defaultdict(list)
        for prompt, command in rows:
            by_command[command].append(prompt)
            args = shlex.split(command)
            if "--out" in args:
                self.assertIn(args[args.index("--out") + 1], prompt)
            if "--plan" in args:
                self.assertIn(args[-1], prompt)
            if args[1] == "get":
                self.assertIn(args[2], prompt)
            if args[1] == "apply":
                self.assertIn(args[2], prompt)
        for command, prompts in by_command.items():
            if ".dispatch" in command:
                menu_prompts = [prompt for prompt in prompts if "Index excerpt:" in prompt]
                self.assertTrue(menu_prompts)
                for prompt in menu_prompts:
                    for kind in ("service", "workflow", "policy", "module"):
                        self.assertIn(f"{kind}.dispatch", prompt)
            if command == "flatcode show Item":
                self.assertTrue(all("unqualified" in prompt for prompt in prompts))
            if command == "flatcode show record.Item":
                self.assertTrue(all("fully qualified" in prompt for prompt in prompts))


class DatasetBoundaries(unittest.TestCase):
    def test_training_and_evaluation_use_distinct_businesses(self):
        projects = [case.project for split in CASES for case in [*CASES[split], *HANDOFFS[split]]]
        self.assertEqual(set(CASES), set(HANDOFFS))
        self.assertEqual(len(projects), len(set(projects)))

    def test_preview_and_approval_are_distinct_in_every_new_split(self):
        write = "flatcode apply 'plans/work v2.toml' --out 'review app'"
        preview = write + " --preview"
        examples = [("Inspect", preview), ("Approved", write)]
        seen = set()
        for split in ("train", "valid", "challenge"):
            generated = practice("work", split, examples, {})
            fresh = [(q, a) for q, a in generated if (q, a) not in examples]
            self.assertEqual({a for _, a in fresh}, {preview, write})
            for prompt, command in fresh:
                self.assertIn("plans/work v2.toml", prompt)
                self.assertIn("review app", prompt)
                self.assertNotIn(prompt, seen)
                seen.add(prompt)
                if "leave my files alone" in prompt or "Wait for my approval" in prompt:
                    self.assertEqual(command, preview)
        self.assertEqual(practice("work", "test", examples, {}), examples)

    def test_held_out_requests_never_receive_training_scenarios(self):
        case = CASES["test"][0]
        rows = [("Choose the next action", "flatcode task")]
        self.assertEqual(project_rows(case, "test", rows, []), rows)


if __name__ == "__main__":
    unittest.main()

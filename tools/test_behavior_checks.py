"""Exercise generated tests independently of the food-bank example."""

from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

if __package__:
    from . import behavior_checks as checks
else:
    import behavior_checks as checks


POINTS = """
binary = "points"
[capped_sum.reward]
subtotal = 97
cap = 100
below = { row = "2", amount = 2, output = "{total}\\n" }
at = { row = "3", amount = 3, output = "{total}\\n" }
above = { row = "4", amount = 4, output = "{total}\\n" }
"""


class BehaviorChecks(unittest.TestCase):
    def test_first_tied_record_wins_in_both_orders(self):
        rule = {
            "older": {"row": "1 red", "output": "red"},
            "newer": {"row": "2 blue", "output": "blue"},
            "tie": {"row": "2 green", "output": "green"},
        }
        cases = {data: expected for _, data, expected in checks._latest(rule)}
        self.assertEqual(len(cases), 7)
        self.assertEqual(cases["2 green\n2 blue\n"], "green")
        self.assertEqual(cases["2 blue\n2 green\n"], "blue")
        self.assertEqual(cases["2 blue\n1 red\n"], "blue")
        rule["withdrawn"] = {"row": "3 delete", "output": ""}
        cases = {data: expected for _, data, expected in checks._latest(rule)}
        self.assertEqual(len(cases), 10)
        self.assertEqual(cases["3 delete\n2 blue\n"], "")
        self.assertEqual(cases["2 blue\n3 delete\n"], "")
        rule["tie"]["output"] = "blue"
        with self.assertRaisesRegex(ValueError, "different outcomes"):
            list(checks._latest(rule))

    def test_invalid_or_unobservable_boundaries_are_rejected(self):
        for key, value in [
            ("subtotal", True), ("subtotal", -1), ("cap", 2**64),
            ("subtotal", 96), ("prefix", "partial"), ("typo", 1),
            ("above", {"row": "4", "amount": 4, "output": "constant"}),
            ("above", {"row": "2", "amount": 4, "output": "{total}"}),
        ]:
            plan = tomllib.loads(POINTS)
            plan["capped_sum"]["reward"][key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                checks.render(plan)

    def test_examples_are_rust_string_literals(self):
        self.assertEqual(checks._literal('"\\\t\n'), r'"\"\\\u{9}\n"')
        for plan in [{"binary": "points"}, {"binary": "points", "latest": {}},
                     {"binary": 'x"', "latest": {"sample": {}}}]:
            with self.assertRaises(ValueError):
                checks.render(plan)

    def test_unrelated_binary_detects_a_relaxed_reward_cap(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "tests").mkdir()
            (root / "Cargo.toml").write_text(
                '[package]\nname="points"\nversion="0.1.0"\nedition="2024"\n[workspace]\n'
            )
            (root / "points.toml").write_text(POINTS)
            generate = [sys.executable, checks.__file__, "points.toml", "tests/reward.rs"]
            subprocess.run(generate, cwd=root, check=True)
            duplicate = subprocess.run(generate, cwd=root, capture_output=True, text=True)
            self.assertIn("FileExistsError", duplicate.stderr)
            for cap in (100, 101):
                (root / "src/main.rs").write_text(
                    'fn main() { let mut line = String::new();'
                    'std::io::stdin().read_line(&mut line).unwrap();'
                    'let extra = line.trim().parse::<u64>().unwrap();'
                    'println!("{}", 97_u64.saturating_add(extra).min(' + str(cap) + ')); }'
                )
                run = subprocess.run(
                    ["cargo", "test", "--offline", "--test", "reward"],
                    cwd=root, capture_output=True, text=True,
                )
                if cap == 100:
                    self.assertEqual(run.returncode, 0, run.stderr)
                    self.assertIn("3 passed", run.stdout)
                else:
                    self.assertNotEqual(run.returncode, 0)
                    self.assertIn("reward_sum_above_cap ... FAILED", run.stdout)
                    self.assertIn("2 passed; 1 failed", run.stdout)

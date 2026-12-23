"""Check console examples against a real process with persistent local state."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from .console_scenarios import freeze, replay, threshold_cases
else:
    from console_scenarios import freeze, replay, threshold_cases


class ConsoleScenarios(unittest.TestCase):
    def test_each_scenario_starts_clean_but_restarts_keep_history(self):
        with TemporaryDirectory() as directory:
            program = Path(directory) / "counter"
            program.write_text("""#!/bin/sh
while IFS= read -r line; do
    echo x >> events
    awk 'END {print NR}' events
done
""")
            program.chmod(0o700)
            answers = iter(["1", "2", "3"])
            scenario = freeze([["a", ""], ["c"]], lambda _: next(answers))
            replay(program, scenario)
            replay(program, scenario)
            scenario[1][0][1] = "1"
            with self.assertRaisesRegex(AssertionError, "session 2"):
                replay(program, scenario)

    def test_rejects_empty_scenarios_and_injected_lines(self):
        for sessions in ([], [[]], [["a\nb"]], [["x\ry"]], [[42]]):
            with self.assertRaises(ValueError):
                freeze(sessions, str)
        with self.assertRaises(ValueError):
            freeze([["input"]], lambda _: "one\ntwo")

    def test_exact_balance_and_both_neighbours_use_fresh_wallets(self):
        def wallet():
            balance = 0

            def execute(line):
                nonlocal balance
                if line.startswith("SET "):
                    balance = int(line.split()[1])
                    return "OK"
                return "OK" if balance >= 47 else "ERR"

            return execute

        cases = threshold_cases(lambda n: [f"SET {n}", "PAY"], wallet, 100)
        self.assertEqual({n: rows[0][-1][1] for n, rows in cases.items()},
                         {46: "ERR", 47: "OK", 48: "OK"})
        with self.assertRaisesRegex(ValueError, "setup rejected"):
            threshold_cases(lambda n: ["PAY", "PAY"], wallet, 100)
        with self.assertRaisesRegex(ValueError, "upper bound"):
            threshold_cases(lambda n: [f"SET {n}", "PAY"], wallet, 46)

    def test_threshold_neighbours_stay_within_bounds(self):
        for edge in (0, 10):
            cases = threshold_cases(lambda n: [str(n)],
                                    lambda: lambda s: "OK" if int(s) >= edge else "ERR", 10)
            self.assertEqual(list(cases), [0, 1] if edge == 0 else [9, 10])

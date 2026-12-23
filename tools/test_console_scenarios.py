"""Check console examples against a real process with persistent local state."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from .console_scenarios import freeze, replay
else:
    from console_scenarios import freeze, replay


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

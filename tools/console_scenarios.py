"""Freeze line-oriented examples from an independent reference and replay across restarts."""

from collections.abc import Callable, Iterable
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


def _line(value: str) -> str:
    if not isinstance(value, str) or "\n" in value or "\r" in value:
        raise ValueError("expected one line of text")
    return value


def freeze(sessions: Iterable[list[str]], reference: Callable[[str], str]) -> list:
    """Use a fresh trusted reference per scenario. Only input lines come from the coder."""
    result = []
    for session in sessions:
        if not isinstance(session, list) or not session:
            raise ValueError("expected a nonempty list of commands")
        result.append([[_line(line), _line(reference(line))] for line in session])
    if not result:
        raise ValueError("expected at least one session")
    return result


def replay(binary: Path, scenario: list) -> None:
    """Run a trusted executable in one fresh working directory, restarting per session."""
    executable = binary.resolve(strict=True)
    if not scenario:
        raise ValueError("empty scenario")
    with TemporaryDirectory() as directory:
        for index, session in enumerate(scenario, 1):
            if not session or any(not isinstance(pair, list) or len(pair) != 2 for pair in session):
                raise ValueError("expected command and reply pairs")
            commands, replies = zip(*session, strict=True)
            data = "".join(_line(line) + "\n" for line in commands)
            expected = "".join(_line(line) + "\n" for line in replies)
            result = subprocess.run(
                [executable], cwd=directory, input=data, capture_output=True,
                encoding="utf-8", check=True,
            )
            if result.stdout != expected:
                raise AssertionError(f"session {index}: expected {expected!r}, got {result.stdout!r}")


def threshold_cases(
    commands: Callable[[int], list[str]],
    new_reference: Callable[[], Callable[[str], str]],
    maximum: int,
    accepted: str = "OK",
) -> dict[int, list]:
    """Find the first success for a monotone final command, then freeze its neighbours.

    The architect supplies a valid setup at every value. Each probe starts with
    fresh reference state. No result from the application selects the boundary.
    """
    if maximum < 1:
        raise ValueError("expected a positive upper bound")

    def probe(value: int) -> list:
        case = freeze([commands(value)], new_reference())
        if any(reply != accepted for _, reply in case[0][:-1]):
            raise ValueError(f"setup rejected at {value}")
        return case

    low, high = 0, maximum
    if probe(high)[0][-1][1] != accepted:
        raise ValueError("upper bound must succeed")
    while low < high:
        middle = (low + high) // 2
        if probe(middle)[0][-1][1] == accepted:
            high = middle
        else:
            low = middle + 1
    return {
        value: probe(value)
        for value in range(max(0, low - 1), min(maximum, low + 1) + 1)
    }

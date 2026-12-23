"""Select reviewed additions against independently witnessed faults in a trusted Rust app."""

from dataclasses import dataclass
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

if __package__:
    from .fault_review import Detection, compare
    from .regression_pass import _verify, inspect_tests
else:
    from fault_review import Detection, compare
    from regression_pass import _verify, inspect_tests


@dataclass(frozen=True)
class Selection:
    keep: tuple[str, ...]
    missed: tuple[str, ...]
    source: str
    original: dict[str, Detection]
    candidates: dict[str, Detection]
    replay: dict[str, Detection]


def choose(original: dict[str, Detection], candidates: dict[str, Detection],
           names: set[str], required: set[str]) -> tuple[tuple[str, ...], tuple[str, ...]]:
    """Greedily cover new detections, breaking ties by qualified test name."""
    if not original or original.keys() != candidates.keys() or not required <= names:
        raise ValueError("expected matching faults and known required cases")
    gains = {name: set() for name in names}
    missing = set()
    for fault, before in original.items():
        after = candidates[fault]
        if not before.witnesses or before.witnesses != after.witnesses:
            raise ValueError(f"independent evidence changed for {fault}")
        if set(after.project) - names != set(before.project):
            raise ValueError(f"original detections changed for {fault}")
        if not before.project:
            missing.add(fault)
            for name in after.project:
                gains[name].add(fault)
    keep = required.copy()
    for name in required:
        missing -= gains[name]
    while missing and gains:
        best = min(gains, key=lambda name: (-len(gains[name] & missing), name))
        if not gains[best] & missing:
            break
        missing -= gains.pop(best)
        keep.add(best)
    return tuple(sorted(keep)), tuple(sorted(missing))


def _measure(clean, changed, path, faults, counts, independent):
    file = changed / path
    source = (clean / path).read_bytes()
    results = {}
    for fault, (old, new) in faults.items():
        if not old or old == new or source.count(old.encode()) != 1:
            raise ValueError(f"expected one unambiguous change for {fault}")
        file.write_bytes(source.replace(old.encode(), new.encode()))
        results[fault] = compare(clean, changed, counts, independent)
    return results


def select_regressions(binary: Path, root: Path, path: str, approved: str, *,
                       faults: dict[str, tuple[str, str]], counts: dict[str, int],
                       independent: set[str], target: str = "src/lib.rs",
                       production: str | None = None, required: tuple[str, ...] = ()) -> Selection:
    """Replay approved tests and trusted single-file fault edits. Never edit the caller's tree.

    Counts include separate independent Cargo targets. Required names are module-qualified.
    Only use an already reviewed, formatted proposal and a trusted project snapshot.
    """
    if not faults or not approved.strip() or target in independent or target not in counts:
        raise ValueError("supply faults, approved additions and a project target")
    production = production or path
    if not production.startswith("src/") or ".." in Path(production).parts or not production.endswith(".rs"):
        raise ValueError("supply a production source under src/")
    if production.endswith("/tests.rs"):
        raise ValueError("select the production file separately from tests.rs")
    binary = binary.resolve(strict=True)
    with TemporaryDirectory() as directory:
        clean, changed = (Path(directory) / name for name in ("clean", "changed"))
        shutil.copytree(root, clean, ignore=shutil.ignore_patterns(".git", "target"))
        view = inspect_tests(binary, clean, path)
        file = clean / path
        initial = file.read_bytes()
        shutil.copytree(clean, changed)
        original = _measure(clean, changed, production, faults, counts, independent)

        def score(source):
            file.write_bytes(initial)
            view.apply_approved(source)
            names = _verify(view)
            (changed / path).write_bytes(file.read_bytes())
            sizes = {**counts, target: counts[target] + len(names)}
            detections = _measure(clean, changed, production, faults, sizes, independent)
            return {f"{target}::{name}" for name in names}, detections

        names, candidates = score(approved)
        keep, missed = choose(original, candidates, names, {f"{target}::{n}" for n in required})
        parts = []
        for name in keep:
            case = subprocess.check_output(
                [binary, "read", name.rsplit("::", 1)[1]], cwd=clean, text=True,
            ).strip()
            if not case or case not in approved:
                raise ValueError(f"cannot isolate reviewed test {name}")
            parts.append(case)
        indent = "" if path.endswith("/tests.rs") else "    "
        selected = ("\n\n" + indent).join(parts)
        replay = original
        if selected:
            actual, replay = score(selected)
            if actual != set(keep):
                raise ValueError("selected tests changed on replay")
            for fault, result in replay.items():
                expected = set(candidates[fault].project) - (names - actual)
                if set(result.project) != expected or result.witnesses != original[fault].witnesses:
                    raise ValueError(f"selection changed evidence for {fault}")
        return Selection(keep, missed, selected, original, candidates, replay)

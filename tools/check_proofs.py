"""Run optional proofs and check that each rejects a specific implementation bug."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


MUTATIONS = {
    "data.add_band_charge": ("quantity.min(through)", "quantity.max(through)"),
    "data.page_range": ("start..end", "end..start"),
    "backend.time_window": ("start_tick <= now_tick", "start_tick < now_tick"),
    "backend.next_periodic_tick": ("return Some(origin);", "return Some(now);"),
}


def check(cli, project, scratch, pin):
    name = pin.split(".")[-1]
    output = subprocess.check_output([cli, "prove", pin, project], timeout=60)
    report = json.loads(output)
    unit = (project / ".flatcode/proofs" / f"{name}.verus").read_bytes()
    source = (project / "src" / f"{name}.rs").read_bytes()
    for data, key in [(unit, "unit_sha256"), (source, "source_sha256")]:
        if hashlib.sha256(data).hexdigest() != report[key]:
            raise RuntimeError(f"{pin} digest mismatch for {key}")
    before, after = MUTATIONS[pin]
    spec, boundary, body = unit.decode().partition("#[must_use]")
    if report["status"] != "proven" or not boundary or body.count(before) != 1:
        raise RuntimeError(f"Review the proof and mutation for {pin}")
    mutant = scratch / f"{name}.rs"
    mutant.write_text(spec + boundary + body.replace(before, after), encoding="utf-8")
    run = subprocess.run(
        ["verus", *report["flags"], mutant.name],
        cwd=scratch, capture_output=True, timeout=60, check=False,
    )
    failed = json.loads(run.stdout)
    if (run.returncode <= 0 or failed["verification-results"]["errors"] < 1
            or b"postcondition not satisfied" not in run.stderr):
        raise RuntimeError(f"{pin} did not fail at the postcondition")
    return {"proof": report, "rejected_change": [before, after],
            "negative_control": failed["verification-results"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    cli = parser.parse_args().cli.resolve(strict=True)
    with tempfile.TemporaryDirectory() as temp:
        scratch = Path(temp)
        project = scratch / "parts"
        first, *others = MUTATIONS
        options = [arg for pin in others for arg in ("--with", pin)]
        subprocess.run([cli, "assemble", first, project, *options], check=True,
                       stdout=subprocess.DEVNULL, timeout=120)
        print(json.dumps([check(cli, project, scratch, pin) for pin in MUTATIONS], indent=2))


if __name__ == "__main__":
    main()

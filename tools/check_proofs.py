"""Run optional proofs and check that each rejects a specific implementation bug."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


MUTATIONS = {
    "backend.jittered_delay": ("u128::from(sample)", "u128::from(span)"),
    "backend.job_slack": ("checked_sub(duration)", "checked_add(duration)"),
    "backend.next_periodic_tick": ("return Some(origin);", "return Some(now);"),
    "backend.time_window": ("start_tick <= now_tick", "start_tick < now_tick"),
    "data.add_band_charge": ("quantity.min(through)", "quantity.max(through)"),
    "data.align_up_checked": ("value.checked_add(padding)", "value.checked_add(remainder)"),
    "data.center_content_span": ("free / 2", "free / 3"),
    "data.gregorian_days_in_month": ("year % 100 != 0", "year % 100 == 0"),
    "data.grid_index": ("row >= height", "row > height"),
    "data.interpolate_integer_endpoints": (
        "checked_sub(i128::from(start_value))",
        "checked_add(i128::from(start_value))",
    ),
    "data.page_range": ("start..end", "end..start"),
    "data.pcm_frame_count": ("bytes.checked_div(width)", "bytes.checked_div(1)"),
    "data.rescale_range": (
        "i128::from(destination.0).checked_add(scaled)",
        "i128::from(destination.1).checked_add(scaled)",
    ),
    "data.rgb_luma_bt601": ("* 587", "* 586"),
    "data.split_panel_widths": ("preferred_left.clamp(min_left, max_left)", "max_left"),
    "data.utc_offset_epoch_seconds": ("checked_mul(60)", "checked_mul(59)"),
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
        cwd=scratch,
        capture_output=True,
        timeout=60,
        check=False,
    )
    failed = json.loads(run.stdout)
    if (
        run.returncode <= 0
        or failed["verification-results"]["errors"] < 1
        or b"postcondition not satisfied" not in run.stderr
    ):
        raise RuntimeError(f"{pin} did not fail at the postcondition")
    return {
        "proof": report,
        "rejected_change": [before, after],
        "negative_control": failed["verification-results"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    cli = parser.parse_args().cli.resolve(strict=True)
    declared = set()
    while True:
        catalog = json.loads(
            subprocess.check_output(
                [cli, "catalog", "--proof", "--json", "--limit", "100", "--offset", str(len(declared))],
                timeout=60,
            )
        )
        previous = len(declared)
        declared.update(item["pin"].split("@")[0] for item in catalog["results"])
        if len(declared) == catalog["total"]:
            break
        if len(declared) == previous:
            raise RuntimeError("Incomplete proof catalog")
    if declared != MUTATIONS.keys():
        raise RuntimeError(f"Unmatched proofs or mutations: {sorted(declared ^ MUTATIONS.keys())}")
    with tempfile.TemporaryDirectory() as temp:
        scratch = Path(temp)
        project = scratch / "parts"
        first, *others = MUTATIONS
        options = [arg for pin in others for arg in ("--with", pin)]
        subprocess.run(
            [cli, "assemble", first, project, *options],
            check=True,
            stdout=subprocess.DEVNULL,
            timeout=120,
        )
        print(json.dumps([check(cli, project, scratch, pin) for pin in MUTATIONS], indent=2))


if __name__ == "__main__":
    main()

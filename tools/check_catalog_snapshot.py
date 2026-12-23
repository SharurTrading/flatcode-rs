"""Print a candidate catalog fingerprint only after the complete historical suite passes."""
import json
from pathlib import Path
import re
import subprocess
import sys


def build():
    messages = subprocess.check_output([
        "cargo", "build", "--locked", "--bin", "flatcode-dev", "--message-format=json",
    ], text=True)
    events = [json.loads(line) for line in messages.splitlines()]
    binary, = [event for event in events if event.get("executable")
               and event["target"]["name"] == "flatcode-dev"]
    directory, = [Path(event["out_dir"]) for event in events
                  if event["reason"] == "build-script-executed"
                  and event["package_id"] == binary["package_id"]]
    return binary["executable"], (directory / "catalog.sha256").read_text()


def suite(command, pattern):
    output = subprocess.check_output(command, text=True)
    summaries = re.findall(pattern, output)
    if len(summaries) != 1:
        raise RuntimeError(f"Missing or incomplete result from {command}: {output[-1000:]}")
    print(summaries[0], file=sys.stderr)


def main():
    binary, fingerprint = build()
    passed = r"test result: ok\. [1-9]\d* passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
    suite(["cargo", "test", "--locked", "--test", "components"], passed)
    suite(["./check", "properties"], passed)
    suite(["./check", "kani"], r"Complete - [1-9]\d* successfully verified harnesses, 0 failures, \d+ total")
    proofs = json.loads(subprocess.check_output([sys.executable, "tools/check_proofs.py", binary]))
    if not proofs:
        raise RuntimeError("No proofs checked")
    print(f"{len(proofs)} proofs and negative controls passed", file=sys.stderr)
    if (binary, fingerprint) != build():
        raise RuntimeError("Catalog inputs changed during verification")
    print(fingerprint)


if __name__ == "__main__":
    main()

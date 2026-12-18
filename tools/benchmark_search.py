"""Measure end-to-end CLI discovery on the saved regression corpus."""

import argparse
import json
import math
from pathlib import Path
import statistics
import subprocess
import time


ROOT = Path(__file__).resolve().parents[1]


def measure(cli, descriptions, rounds, clock_ns):
    elapsed_ms = []
    first = shortlisted = 0
    for iteration in range(rounds):
        for target, query in descriptions:
            command = [cli, "search", "--modules", "--json", "--limit", "3", query]
            start = clock_ns()
            response = subprocess.check_output(command, timeout=30)
            elapsed_ms.append((clock_ns() - start) / 1_000_000)
            hits = [item["pin"].partition("@")[0] for item in json.loads(response)["results"]]
            if iteration == 0:
                first += hits[:1] == [target]
                shortlisted += target in hits
    elapsed_ms.sort()
    return {
        "queries": len(descriptions),
        "first": first,
        "top_three": shortlisted,
        "processes": len(elapsed_ms),
        "median_ms": round(statistics.median(elapsed_ms), 3),
        "p95_ms": round(elapsed_ms[math.ceil(0.95 * len(elapsed_ms)) - 1], 3),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="path to the built flatcode executable")
    parser.add_argument("--rounds", type=int, default=3)
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    binary = args.cli.resolve(strict=True)
    catalog = subprocess.check_output(
        [binary, "catalog", "--modules", "--limit", "1", "--json"], timeout=30
    )
    corpus = ROOT / "tests/fixtures/discovery.tsv"
    descriptions = [line.split("\t", 1) for line in corpus.read_text(encoding="utf-8").splitlines()]
    result = measure(binary, descriptions, args.rounds, time.perf_counter_ns)
    print(json.dumps({"modules": json.loads(catalog)["total"], **result}, indent=2))


if __name__ == "__main__":
    main()

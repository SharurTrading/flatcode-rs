"""Measure end-to-end CLI discovery on the saved regression corpus."""

import argparse
import json
import math
from pathlib import Path
import statistics
import subprocess
import time


ROOT = Path(__file__).resolve().parents[1]


def catalog_ids(cli):
    """Check the complete inventory independently of search ranking."""
    ids = set()
    offset = 0
    while True:
        response = subprocess.check_output(
            [cli, "catalog", "--modules", "--limit", "512", "--offset", str(offset), "--json"],
            timeout=30,
        )
        page = json.loads(response)
        ids.update(item["pin"].partition("@")[0] for item in page["results"])
        offset += len(page["results"])
        if offset >= page["total"]:
            return ids
        if not page["results"]:
            raise ValueError("incomplete catalog page")


def measure(cli, descriptions, rounds, clock_ns, inventory):
    elapsed_ms = []
    first = shortlisted = 0
    uncovered = []
    missed = []
    for iteration in range(rounds):
        for target, query in descriptions:
            command = [cli, "search", "--modules", "--json", "--limit", "3", query]
            start = clock_ns()
            response = subprocess.check_output(command, timeout=30)
            elapsed_ms.append((clock_ns() - start) / 1_000_000)
            hits = [item["pin"].partition("@")[0] for item in json.loads(response)["results"]]
            if iteration == 0:
                available = inventory.intersection(target.split(","))
                if not available:
                    uncovered.append(query)
                elif available.isdisjoint(hits):
                    missed.append(query)
                else:
                    first += hits[0] in available
                    shortlisted += 1
    elapsed_ms.sort()
    return {
        "queries": len(descriptions),
        "covered": len(descriptions) - len(uncovered),
        "first": first,
        "top_three": shortlisted,
        "uncovered": uncovered,
        "missed": missed,
        "processes": len(elapsed_ms),
        "median_ms": round(statistics.median(elapsed_ms), 3),
        "p95_ms": round(elapsed_ms[math.ceil(0.95 * len(elapsed_ms)) - 1], 3),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="path to the built flatcode executable")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument(
        "--corpus", type=Path, default=ROOT / "tests/fixtures/discovery.tsv",
        help="TSV with comma-separated acceptable module IDs (or - for no known fit), then the query",
    )
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    binary = args.cli.resolve(strict=True)
    inventory = catalog_ids(binary)
    descriptions = [
        line.split("\t", 1) for line in args.corpus.read_text(encoding="utf-8").splitlines()
    ]
    if not descriptions:
        parser.error("empty corpus")
    result = measure(binary, descriptions, args.rounds, time.perf_counter_ns, inventory)
    print(json.dumps({"modules": len(inventory), **result}, indent=2))


if __name__ == "__main__":
    main()

"""Try a Graphify declaration lookup before normal Flatcode discovery.

Use a graph built with Graphify 0.9.131 from an isolated copy of catalog/rust.
Only public type names are eligible. No graph edge supplies a dependency.
"""

import argparse
import json
from pathlib import Path
import re
import subprocess


def declaration(graph, name):
    candidates = [
        node for node in graph["nodes"]
        if node.get("_origin") == "ast" and node.get("label") == name
        and node.get("_rust_declaration_count") == 1
    ]
    if len(candidates) != 1:
        return None
    node = candidates[0]
    line = re.fullmatch(r"L([1-9][0-9]*)", node.get("source_location", ""))
    if not line:
        return None
    return node.get("source_file"), int(line.group(1))


def source_path(item):
    module = item["pin"].partition("@")[0].split(".")[-1]
    return f"{item['folder']}/{module}.rs"


def owner(name, location, catalog, preview):
    path, line = location
    matches = [item for item in catalog if source_path(item) == path]
    if len(matches) != 1:
        return None
    item = matches[0]
    if item["use"] != "module" or item["compatibility"] != "Compatible" or item["open_slots"]:
        return None
    # Check the proposed location against the Rust in the current binary.
    source = preview(item["pin"]).split("#[cfg(test)]", 1)[0].splitlines()
    pattern = rf"^pub (?:struct|enum|trait|type) {re.escape(name)}\b"
    if line > len(source) or not re.match(pattern, source[line - 1]):
        return None
    return item["pin"]


def lookup(cli, graph_file, query):
    if not re.fullmatch(r"[A-Z][A-Za-z0-9_]*", query):
        return None
    location = declaration(json.loads(graph_file.read_text(encoding="utf-8")), query)
    if not location:
        return None

    def read(*args):
        return subprocess.check_output([cli, *args], text=True, timeout=30)

    catalog = json.loads(read("catalog", "--modules", "--json"))
    if len(catalog["results"]) != catalog["total"]:
        return None
    return owner(query, location, catalog["results"], lambda pin: read("preview", pin))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("graph", type=Path, help="graphify-out/graph.json")
    parser.add_argument("query", help="type name or short description")
    args = parser.parse_args()
    cli = args.cli.resolve(strict=True)
    if args.query.startswith("--"):
        parser.error("expected a search query")
    try:
        pin = lookup(cli, args.graph, args.query)
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        parser.error(str(error))
    raise SystemExit(subprocess.call([cli, "search", pin or args.query]))


if __name__ == "__main__":
    main()

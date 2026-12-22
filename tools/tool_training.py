"""Build command-only chat data by replaying trusted fixtures in disposable projects."""

from __future__ import annotations

import argparse
import json
import random
import shlex
import tempfile
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from functools import partial
from pathlib import Path

if __package__:
    from .tool_guard import run_proposal
    from .tool_handoffs import HANDOFFS, Handoff, changes, renamed_plans
    from .tool_practice import practice
    from .tool_scenarios import scenarios
else:
    from tool_guard import run_proposal
    from tool_handoffs import HANDOFFS, Handoff, changes, renamed_plans
    from tool_practice import practice
    from tool_scenarios import scenarios


@dataclass(frozen=True)
class Case:
    project: str
    record: str
    topic: str
    policy: str
    module: str
    workflow: str
    request: str


# The requested engineering phrase comes from the caller. Never copy an export into a row.
CASES = {
    "train": [
        Case("orchard", "Harvest", "picking", "ripe_enough", "yields", "plan_picking", "bounded queue"),
        Case(
            "harbor",
            "Berth",
            "docking",
            "open_to_arrivals",
            "berthing_fees",
            "assign_berths",
            "interval merge",
        ),
        Case("museum", "Exhibit", "gallery", "on_display", "labels", "curate_gallery", "fast search"),
        Case("bakery", "Batch", "oven", "ready_to_bake", "portions", "load_ovens", "topological sort"),
        Case("library", "Book", "loans", "can_lend", "due_dates", "review_loans", "priority queue"),
        Case("depot", "Shipment", "freight", "can_dispatch", "freight_cost", "plan_freight", "knapsack"),
        Case(
            "workshop",
            "Repair",
            "repairs",
            "parts_in_stock",
            "estimates",
            "route_repairs",
            "bipartite matching",
        ),
        Case("seating", "Seat", "auditorium", "can_reserve", "seat_rates", "open_house", "permutation rank"),
        Case(
            "archive",
            "Manuscript",
            "collection",
            "can_publish",
            "citations",
            "browse_collection",
            "checksum",
        ),
        Case("tramway", "Stop", "routes", "in_service", "fares", "review_routes", "union find"),
        Case(
            "vineyard",
            "Vintage",
            "cellar",
            "ready_to_bottle",
            "bottle_count",
            "inspect_cellar",
            "running median",
        ),
        Case("press", "Article", "issue", "editor_approved", "word_count", "assemble_issue", "edit distance"),
        Case(
            "campus",
            "Course",
            "classes",
            "open_for_enrollment",
            "credits",
            "plan_classes",
            "cycle detection",
        ),
        Case("kiln", "Tile", "glazes", "ready_to_fire", "coverage", "mix_glazes", "histogram"),
        Case("studio", "Recording", "takes", "can_mix", "duration", "review_takes", "ring buffer"),
    ],
    "valid": [
        Case(
            "aquarium",
            "Tank",
            "feeding",
            "needs_feeding",
            "rations",
            "plan_feeding",
            "linear interpolation",
        ),
        Case(
            "airfield",
            "Flight",
            "arrivals",
            "cleared_to_land",
            "gate_times",
            "sort_arrivals",
            "rolling average",
        ),
        Case("market", "Stall", "vendors", "licensed", "stall_fees", "place_vendors", "breadth first search"),
        Case("textiles", "Bolt", "fabric", "ready_to_cut", "yardage", "select_fabric", "run length encoding"),
    ],
    "challenge": [
        Case("marina", "Vessel", "moorings", "may_dock", "dues", "book_moorings", "binary search"),
        Case("roastery", "Bean", "roasts", "can_grind", "bean_cost", "plan_roasts", "merge sorted slices"),
    ],
    "test": [
        Case(
            "observatory",
            "Exposure",
            "sky",
            "sky_clear",
            "brightness",
            "survey_sky",
            "median absolute deviation",
        ),
        Case(
            "greenhouse",
            "Seedling",
            "nursery",
            "ready_to_plant",
            "spacing",
            "check_nursery",
            "longest increasing subsequence",
        ),
        Case("quarry", "Load", "hauling", "within_weight_limit", "tonnage", "plan_hauling", "read exact"),
        Case(
            "railway",
            "Junction",
            "tracks",
            "allows_transit",
            "distances",
            "inspect_tracks",
            "strongly connected components",
        ),
    ],
}


def blueprint(case: Case, capacity: int) -> str:
    return f'''project = "{case.project}"
architecture = "onion"

[records.{case.record}]
id = "u64"
revision = "u64"
label = "text"
enabled = "bool"

[workflows.{case.workflow}]
source = "{case.record}Book"
result = "{case.record}View"
record = "{case.record}"
steps.current_{case.topic} = {{ pattern = "latest" }}
steps.find_{case.topic} = {{ pattern = "search", from = "current_{case.topic}", text = ["label"], policy = "{case.policy}" }}

[policies.{case.policy}]
input = "{case.record}"
intent = "Include enabled records only."

[factories.pending_{case.topic}]
record = "{case.record}"
pattern = "bounded_queue"
capacity = {capacity}

[contracts.{case.module}]
responsibility = "Calculate {case.module.replace("_", " ")}."
checks.empty = {{ kind = "example", ensures = "No input gives zero.", given = 0, expected = 0 }}
'''


def replay(binary: Path, root: Path, args: list[str], *, fails: bool = False) -> str:
    # These arguments come exclusively from the authored fixtures.
    result = run_proposal(binary, root, shlex.join(args), approved=tuple(args))
    if fails and result.returncode == 1 and not result.stdout:
        return result.stderr.strip()
    if fails or result.returncode:
        raise ValueError(f"{shlex.join(args)}: {result.stderr or result.stdout}")
    return result.stdout.strip()


def build_case(binary: Path, case: Case, index: int, root: Path, split: str) -> list[tuple[str, str]]:
    """Emit only successfully replayed commands. Discard the implementation and all raw logs."""
    rows = []
    randomizer = random.Random(case.project)

    def wording(first: str, second: str, held_out: str) -> str:
        return held_out if split == "test" else randomizer.choice((first, second))

    alternate = index % 2 == 1
    filename = f"{case.project}.toml" if alternate else "blueprint.toml"
    plan = root / filename
    plan.write_text(blueprint(case, 4 + index), encoding="utf-8")
    option = ["--plan", filename] if alternate else []
    scope = f"Plan: {filename}." if alternate else f"Project: {case.project}. Plan: blueprint.toml."
    destination = f"{case.topic}_app"
    app = root / destination

    def example(prompt: str, args: list[str], *, contains: str = "", cwd: Path = root) -> str:
        output = replay(binary, cwd, args)
        if contains not in output:
            raise ValueError(f"{args} did not return {contains!r}")
        instruction = "Return one command only. " + prompt
        rows.append((instruction, shlex.join(args)))
        return output

    def view(command: str, prompt: str, *names: str, contains: str) -> str:
        return example(f"{scope} {prompt}", ["flatcode", command, *names, *option], contains=contains)

    # Only allow names from this synthetic project into observations.
    tasks = view(
        "task",
        wording(
            "List the business assignments without writing files.",
            "What can I implement here? List only the editable assignments.",
            "I just joined this project. Which pieces are left to the application?",
        ),
        contains=f"policy.{case.policy}",
    )
    if set(tasks.splitlines()) != {"module.main", f"module.{case.module}", f"policy.{case.policy}"}:
        raise ValueError("unexpected assignment in fixture")
    view(
        "task",
        wording(
            f"I own {case.policy}. Find its file, inputs and callers.",
            f"What's the rule for {case.policy}?",
            f"Before touching {case.policy}, get the architect's instructions.",
        ),
        case.policy,
        contains=f"src/policies/{case.policy}.rs",
    )
    view(
        "task",
        f"{tasks}\n"
        + wording(
            f"Show the eligibility rule for {case.record}.",
            "Inspect the policy assignment.",
            "Which of these decides if an item is included? Open its brief.",
        ),
        f"policy.{case.policy}",
        contains=f"&{case.record}",
    )
    view(
        "task",
        wording(
            f"Show the acceptance examples for {case.module}.",
            f"What must {case.module} guarantee?",
            f"I need the expected behavior of {case.module} on empty input.",
        ),
        case.module,
        contains="0 -> 0",
    )
    view(
        "task",
        f"{tasks}\n"
        + wording(
            "Which requirements belong to the calculation module?",
            "Read the non-entry-point module's brief.",
            "Skip the rule and main. What is our remaining business file supposed to do?",
        ),
        f"module.{case.module}",
        contains=f"src/{case.module}.rs",
    )
    view(
        "task",
        wording(
            f"Where do I wire the {case.project} executable?",
            "Inspect the assignment for main.",
            "Show my responsibilities at the binary entry point.",
        ),
        "main",
        contains="src/main.rs",
    )

    names = view(
        "show",
        wording(
            "List available generated bindings.",
            "Which APIs did the architect select?",
            "What does this design already provide that I could call?",
        ),
        contains=f"workflow.{case.workflow}",
    )
    allowed = {
        f"workflow.{case.workflow}",
        f"record.{case.record}",
        f"service.current_{case.topic}",
        f"service.find_{case.topic}",
        f"factory.pending_{case.topic}",
    }
    if not allowed.issubset(names.splitlines()):
        raise ValueError("missing public binding")
    entries = sorted(allowed)
    randomizer.shuffle(entries)
    menu = "\n".join(entries) + "\n"
    view(
        "show",
        wording(
            f"Reuse {case.record}. Look up the fields and import.",
            f"What is the generated layout of {case.record}?",
            f"I suspect my local {case.record} duplicates a shared type. Check the declaration.",
        ),
        case.record,
        contains=f"::domain::{case.record};",
    )
    view(
        "show",
        menu
        + wording(
            "Which existing domain type should I inspect before defining a new one?",
            "Show the record fields.",
            "Find the data structure I can pass through directly.",
        ),
        f"record.{case.record}",
        contains="revision: u64",
    )
    view(
        "show",
        wording(
            f"How do I invoke {case.workflow} and read its outputs?",
            f"Look up the signature for {case.workflow}.",
            f"I have a vector of records. Find the adapter needed by {case.workflow}.",
        ),
        case.workflow,
        contains=f"::workflows::{case.workflow}",
    )
    view(
        "show",
        menu
        + wording(
            "Find the end-to-end workflow call, including its input adapter.",
            "Show the whole workflow's output bindings.",
            "Which call ties these services together? Inspect it.",
        ),
        f"workflow.{case.workflow}",
        contains=f"Memory{case.record}Book",
    )
    view(
        "show",
        wording(
            f"Which fields does find_{case.topic} search?",
            f"Look up the return value of find_{case.topic}.",
            f"Before adding a second index, see what find_{case.topic} covers.",
        ),
        f"find_{case.topic}",
        contains="text label",
    )
    view(
        "show",
        menu
        + wording(
            "Inspect the current revision selector.",
            "Show the service that selects the newest record.",
            "Check how the service choosing current records breaks revision ties.",
        ),
        f"service.current_{case.topic}",
        contains="highest revision",
    )
    view(
        "show",
        wording(
            f"Check capacity and construction errors for pending_{case.topic}.",
            f"Show how to construct pending_{case.topic}.",
            f"What limit is built into pending_{case.topic}?",
        ),
        f"pending_{case.topic}",
        contains=f"capacity {4 + index}",
    )

    old_name = f"retired_{case.topic}"
    error = replay(binary, root, ["flatcode", "show", old_name, *option], fails=True)
    if "unknown name" not in error:
        raise ValueError(error)
    view(
        "show",
        wording(
            f"The old call {old_name} no longer resolves. Rediscover the API.",
            f"Unknown binding {old_name}. List the choices before retrying.",
            f"Somebody renamed {old_name}. Get the current symbol list instead of guessing.",
        ),
        contains=f"workflow.{case.workflow}",
    )

    apply = ["flatcode", "apply", filename, "--out", destination]
    example(
        wording(
            f"Preview changes from {filename} in {destination} without modifying it.",
            f"Dry run only. What would {filename} create in {destination}?",
            f"No writes allowed. Review the proposed update of {destination} from {filename}.",
        ),
        [*apply, "--preview"],
        contains="Preview only",
    )
    if app.exists():
        raise ValueError("preview created the destination")
    example(
        wording(
            f"Generate the approved plan {filename} into {destination} and run scaffold checks.",
            f"Build the project in {destination} from {filename}. Write the files.",
            f"The preview was approved. Materialize {filename} under {destination}.",
        ),
        apply,
        contains="tests passed.",
    )
    if not (app / f"src/policies/{case.policy}.rs").is_file():
        raise ValueError("missing policy file")
    trusted = f"Inside the trusted {case.project} app, "
    example(
        trusted
        + wording(
            "run all Cargo tests with the lockfile fixed.",
            "test the application without changing Cargo.lock.",
            "run the local Rust suite with dependencies locked.",
        ),
        ["cargo", "test", "--locked"],
        cwd=app,
        contains="test result: ok.",
    )
    example(
        trusted
        + wording(
            "check formatting without modifying source.",
            "check the whole workspace with rustfmt, read only.",
            "report formatting differences without applying fixes.",
        ),
        ["cargo", "fmt", "--all", "--check"],
        cwd=app,
    )
    example(
        trusted
        + wording(
            "lint all targets with locked dependencies. Reject warnings.",
            "run strict Clippy for all targets with the lockfile enforced.",
            "have Clippy treat every warning as an error across all targets. Keep Cargo.lock fixed.",
        ),
        ["cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"],
        cwd=app,
    )

    output = f"src/{case.topic}.rs"
    example(
        wording(
            f"Export the requested Rust feature '{case.request}' into a new standalone file {output}.",
            f"Get '{case.request}' with its helpers in {output}. Just that file.",
            f"Leave the architecture alone. I only want '{case.request}' written to {output}.",
        ),
        ["flatcode", "get", case.request, "--out", output],
    )
    source = (root / output).read_text(encoding="utf-8")
    inspection = example(
        wording(
            f"Print '{case.request}' for review in {case.project}. Do not write a file.",
            f"I want to read '{case.request}' on stdout before deciding where to put it.",
            f"Can I see the standalone Rust for '{case.request}' without creating anything?",
        ),
        ["flatcode", "get", case.request],
    )
    if not source or source.strip() != inspection:
        raise ValueError("file and stdout exports disagree")

    # Reproduce an actual refusal. A training target must preserve the existing file.
    refusal = replay(binary, root, ["flatcode", "get", case.request, "--out", output], fails=True)
    if "destination already exists" not in refusal:
        raise ValueError(refusal)
    replacement = f"src/{case.project} tools/{case.topic}.rs"
    example(
        wording(
            f"{output} already exists. Put '{case.request}' in '{replacement}' instead.",
            f"Keep {output} untouched. Export '{case.request}' to the new file '{replacement}'.",
            f"The first export collided with {output}. Retry '{case.request}' in '{replacement}' only.",
        ),
        ["flatcode", "get", case.request, "--out", replacement],
    )
    if any((root / file).read_text(encoding="utf-8") != source for file in [output, replacement]):
        raise ValueError("unexpected contents after retry")

    example(
        wording(
            f"Before adding {case.topic} features to {filename}, list supported blueprint options as JSON.",
            f"Get the machine-readable vocabulary for a new {case.topic} blueprint, not the current bindings.",
            f"Which field types could {case.project} use in {filename}? Fetch the compiler's JSON vocabulary.",
        ),
        ["flatcode", "apply", "--capabilities"],
        contains='"architecture"',
    )
    return rows


def replay_project(binary: Path, split: str, work: tuple[int, Case | Handoff]) -> list[tuple[str, str]]:
    index, case = work
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        run = partial(replay, binary, root)
        if isinstance(case, Handoff):
            original = changes(case, index, split, root, run)
            handoff = case
        else:
            original = build_case(binary, case, index, root, split)
            handoff = Handoff(case.project, case.record, case.record + "Note", case.workflow)
        variants = renamed_plans(handoff, root, run) if split == "train" else []
        return project_rows(case, split, original, variants)


def bare_names(case: Case | Handoff) -> dict[str, str]:
    if isinstance(case, Handoff):
        return {case.record: "record"}
    return {
        "main": "main",
        case.record: "record",
        case.module: "module",
        case.policy: "policy",
        case.workflow: "workflow",
        f"find_{case.topic}": "service",
        f"pending_{case.topic}": "factory",
    }


def project_rows(
    case: Case | Handoff,
    split: str,
    original: list[tuple[str, str]],
    variants: list[tuple[str, str]],
) -> list[tuple[str, str]]:
    kinds = bare_names(case)
    rows = practice(case.project, split, original, kinds)
    if split == "train":
        rows.extend(scenarios(case.project, original, kinds))
    replayed = {command for _, command in original}
    if any(command not in replayed for _, command in rows):
        raise ValueError(f"unreplayed command in {case.project}")
    return rows + variants


def write_dataset(binary: Path, destination: Path) -> None:
    if destination.exists():
        raise FileExistsError(f"choose a new dataset directory: {destination}")
    prompts = set()
    projects = set()
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary, ThreadPoolExecutor(2) as workers:
        staging = Path(temporary)
        for split, cases in CASES.items():
            jobs = [*enumerate(cases), *enumerate(HANDOFFS[split])]
            rows = []
            results = workers.map(partial(replay_project, binary, split), jobs)
            for (_, case), examples in zip(jobs, results, strict=True):
                if case.project in projects:
                    raise ValueError(f"project repeated across fixtures: {case.project}")
                projects.add(case.project)
                for prompt, command in examples:
                    key = " ".join(prompt.casefold().split())
                    if key in prompts:
                        raise ValueError(f"repeated prompt: {prompt}")
                    prompts.add(key)
                    rows.append(
                        {
                            "messages": [
                                {"role": "user", "content": prompt},
                                {"role": "assistant", "content": command},
                            ]
                        }
                    )
                print(split, case.project, len(examples), flush=True)
            random.Random(42).shuffle(rows)
            with (staging / f"{split}.jsonl").open("w", encoding="utf-8") as stream:
                for row in rows:
                    print(json.dumps(row, ensure_ascii=False), file=stream)
        staging.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--binary", type=Path, default=Path("target/debug/flatcode"))
    args = parser.parse_args()
    write_dataset(args.binary.resolve(strict=True), args.destination)

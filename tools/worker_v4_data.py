"""Build native Flatcode tool conversations from replayed navigation fixtures."""

from __future__ import annotations

import argparse
import json
import random
import shlex
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from functools import partial
from pathlib import Path

if __package__:
    from .navigation_cases import CASES, Project, make_workspace
    from .tool_guard import _requires_approval, run_proposal
    from .tool_handoffs import HANDOFFS, Handoff, revision
else:
    from navigation_cases import CASES, Project, make_workspace
    from tool_guard import _requires_approval, run_proposal
    from tool_handoffs import HANDOFFS, Handoff, revision


GUIDE = (
    "Flatcode guide: task for assignments, show for declarations and direct references, "
    "apply --preview for proposed changes, apply for approved writes, get for one feature. "
    "In generated projects use map, find, show, impact, issues, read NAME [NAME ...], context, trace, tests, "
    "evidence, changes and diagnose for read-only maintenance. Use Cargo for approved project checks."
)


@dataclass(frozen=True)
class Subject:
    key: str
    description: str


def subjects(case: Project) -> tuple[Subject, ...]:
    label = case.plural.replace("_", " ")
    return (
        Subject(f"record.{case.record}", f"the shared {case.record} type"),
        Subject(f"record.{case.related}", f"the linked {case.related} type"),
        Subject(f"workflow.{case.workflow}", f"the end-to-end {case.family} workflow"),
        Subject(f"service.{case.current}", f"the current-revision selector for {label}"),
        Subject(f"service.{case.selected}", f"the filtered {label} search"),
        Subject(f"service.{case.extra}", f"the {'dependency schedule' if case.mode == 'schedule' else 'revision consensus'} for {label}"),
        Subject(f"service.{case.lookup}", f"the {case.related} ID lookup"),
        Subject(f"policy.{case.policy}", f"the {case.flag} eligibility rule"),
        Subject(f"factory.{case.queue}", f"the incoming {case.related} buffer"),
        Subject(f"module.{case.report}", f"the local {case.quantity.replace('_', ' ')} report"),
        Subject(case.amount, f"the per-record {case.quantity.replace('_', ' ')} calculation"),
        Subject(f"{case.report_path}:7", f"the report function declared on line 7 of {case.report_path}"),
        Subject("src/review.rs", "the locally added manual-review module"),
    )


def grouped_reads(case: Project) -> tuple[tuple[tuple[str, ...], tuple[str, ...]], ...]:
    record = f"record.{case.record}"
    policy = f"policy.{case.policy}"
    workflow = f"workflow.{case.workflow}"
    current = f"service.{case.current}"
    selected = f"service.{case.selected}"
    report = f"module.{case.report}"
    review = "src/review.rs"
    test = f"tests/{case.family}_totals.rs"
    return (
        ((record, policy), (
            f"Review the shared data definition and eligibility implementation together. Read {record} then {policy} in one request.",
            f"I need both current source bodies for the gate review: {record}, {policy}. Fetch them together in that order.",
            f"Retrieve the source for the {case.record} type and its decision rule in one call, using {record} followed by {policy}.",
        )),
        ((workflow, current, selected), (
            f"Read these three implementations in one pass: {workflow}, {current}, {selected}. I am following the call chain.",
            f"Open the source of the orchestration and its two inputs in this order: {workflow}, {current}, {selected}.",
            f"Prepare a source comparison of {workflow}, {current} and {selected}. Fetch all three bodies together in that order.",
        )),
        ((report, review, test), (
            f"Collect the three local files for the maintenance handoff in one source request: {report}, {review}, {test}.",
            f"Read the working implementation, review helper and integration test together. Select {report}, {review}, {test} in sequence.",
            f"Fetch this implementation and the two nearby review files as a batch: {report}, {review}, {test}. Preserve that order.",
        )),
    )


# The final wording in each group is held out from training. The named selector
# identifies the exact target even when a similar binding or function also exists.
REQUESTS = {
    "show": (
        "What's the current declaration and signature of {description}? Key {key}.",
        "I need the file, direct references, and applied intent for {key} ({description}).",
        "Before deciding if the interface needs a change, inspect the declaration for {key}.",
        "For {description}, give me the declared interface and its immediate links. Use {key}.",
    ),
    "read": (
        "Open the actual source of {description}, using {key}. I need the implementation body.",
        "I know the declaration for {key}. Now read the source itself.",
        "Fetch the current code for {key} ({description}) so I can review the implementation.",
        "The signature alone is insufficient. Retrieve the source text at {key}.",
    ),
    "context": (
        "Collect a compact maintenance brief for {key}: ownership, assignment, declarations, relevant callers and tests.",
        "I'm handing off {description}. Pull the current code context and obligations for {key}.",
        "Before editing {key}, assemble the local maintenance context in one lookup.",
        "A colleague is taking over {description}. Gather the surrounding implementation and contract context for {key}.",
    ),
    "trace": (
        "Follow {description} from {key} through its planned and source dependencies.",
        "Where does {key} get its inputs and calls from? Walk upstream transitively.",
        "Trace dependency chains starting at {key}, including the intended design and current source references.",
        "Investigate how {description} is assembled. Traverse the dependency chain from {key}.",
    ),
    "impact": (
        "If the interface of {key} changes, which downstream callers and tests might need revisiting?",
        "Estimate what would be affected by a change to {description}, using {key}.",
        "Check dependent code transitively before modifying {key}.",
        "Assess the possible ripple effects of changing {description}. The starting selector is {key}.",
    ),
    "tests": (
        "Locate the declared tests that may cover {description}. Use {key}; leave execution for later.",
        "Before I edit {key}, find relevant test locations and names.",
        "Which test declarations refer to {key}? Just locate them.",
        "Prepare a test review for {description}. Retrieve candidate tests for {key} without running them.",
    ),
    "evidence": (
        "What validation evidence is currently available for {key}? Include any declared obligations and limits.",
        "Review the evidence and verification scope for {description} under {key}, without starting checks.",
        "I have to report what has actually been established for {key}. Inspect its evidence status.",
        "For {description}, distinguish the checks and declarations from recorded results. Inspect {key} read-only.",
    ),
}


GLOBAL_REQUESTS = {
    "map": (
        "I just took over this app. Show the applied architecture and local file layout.",
        "Which major components and relationships are present in this generated checkout?",
        "Give me the project-wide structural orientation before I choose a component.",
        "We're discussing architecture, not a single function. Get an inventory of the generated project and local files.",
        "Show the whole project's current mapped structure. I need to locate the main features.",
        "Get an overview of bound records, services, workflows and application files.",
        "What did the architecture resolve to in the checkout I'm in? Show the broad structure.",
    ),
    "issues": (
        "Which files are missing, unreadable, changed or still have scaffold starter content?",
        "Look for structural warnings and untouched assignments in the active project.",
        "Before review, list outstanding source and scaffold notices. Leave source as-is.",
        "What project problems can Flatcode detect without building anything?",
        "Surface outstanding inspection notices for this generated tree.",
        "Report missing generated files, parse problems and incomplete starters.",
        "Investigate why there are project inspection notices. List the detected issues.",
    ),
    "changes": (
        "Which files differ from the last application of the blueprint? Show actual drift.",
        "List the working tree changes since Flatcode generated the project.",
        "I need a changed-file report relative to the applied scaffold.",
        "What has been added, modified or removed since the last scaffold application?",
        "Check current drift against our applied baseline before we review the edits.",
        "Inspect the differences since apply including newly added local files; leave the files intact.",
        "Audit the edits relative to the last applied design snapshot.",
    ),
}


class Replay:
    """Cache one observation per distinct command in an unchanging fixture."""

    def __init__(self, binary: Path, root: Path):
        self.binary = binary
        self.root = root
        self.results: dict[tuple[str, ...], tuple[int, str]] = {}

    def __call__(self, *args: str, fails: bool = False) -> str:
        command = ("flatcode", *args)
        if command not in self.results:
            result = run_proposal(self.binary, self.root, shlex.join(command))
            self.results[command] = (result.returncode, (result.stderr if result.returncode else result.stdout).strip())
        code, output = self.results[command]
        if code != int(fails) or not output:
            raise ValueError(f"{self.root}: {shlex.join(command)}: exit {code}: {output}")
        return output


def conversation(*turns: str) -> dict:
    return {"messages": [
        {"role": "user" if idx % 2 == 0 else "assistant", "content": message}
        for idx, message in enumerate(turns)
    ]}


def cmd(*args: str) -> str:
    return shlex.join(("flatcode", *args))


def observed_line(output: str, pattern: str) -> str:
    for line in output.splitlines():
        if pattern in line:
            return line
    raise ValueError(f"expected {pattern!r} in observation: {output!r}")


def replay_grouped_read(run: Replay, names: tuple[str, ...]) -> str:
    output = run("read", *names)
    labels = [line for line in output.splitlines() if line.startswith("== ") and line.endswith(" ==")]
    locations = [run("show", name).splitlines()[0].split(" ", 1)[1] for name in names]
    expected = [f"== {location} ==" for location in locations]
    if labels != expected:
        raise ValueError(f"grouped read labels {labels!r} differ from selected locations {expected!r}")
    return output


def recovery_rows(case: Project, run: Replay) -> list[dict]:
    family = f"In the generated {case.family} project,"
    report = f"module.{case.report}"
    policy = f"policy.{case.policy}"
    selection = f"service.{case.selected}"
    location = f"{case.report_path}:3"
    duplicate = run("show", "validate", fails=True)
    observed_line(duplicate, f"{case.report_path}:11")
    observed_line(duplicate, "src/review.rs:1")
    run("read", f"{case.report_path}:11")
    run("show", "src/review.rs:1")
    replay_grouped_read(run, (f"{case.report_path}:11", "src/review.rs:1"))
    outdated = f"retired_{case.plural}"
    unknown = run("show", outdated, fails=True)
    search = f"select {case.plural.replace('_', ' ')}"
    selected = run("find", search)
    match = observed_line(selected, case.selected)
    run("context", selection)
    issue = run("issues")
    starter = observed_line(issue, f"src/policies/{case.policy}.rs")
    run("context", policy)
    changes = run("changes")
    changed = observed_line(changes, "src/lib.rs")
    run("context", report)
    run("diagnose", case.diagnostic)
    run("read", location)
    run("tests", report)
    run("evidence", report)
    run("trace", selection)
    run("impact", policy)
    return [
        conversation(
            f"{family} find the current declaration named validate.", cmd("show", "validate"),
            f"Flatcode returned: {duplicate}\nOpen the implementation in {case.report_path}:11.",
            cmd("read", f"{case.report_path}:11"),
        ),
        conversation(
            f"{family} I need to locate the validate function before reviewing the new review module.",
            cmd("show", "validate"),
            f"{duplicate}\nI mean the declaration at src/review.rs:1.",
            cmd("show", "src/review.rs:1"),
        ),
        conversation(
            f"{family} I have two different validate functions in my notes. Locate the declarations.",
            cmd("show", "validate"),
            f"{duplicate}\nRead both implementations together, {case.report_path}:11 first and src/review.rs:1 second.",
            cmd("read", f"{case.report_path}:11", "src/review.rs:1"),
        ),
        conversation(
            f"{family} check the old symbol {outdated}.", cmd("show", outdated),
            f"{unknown}\nSearch the current project for '{search}' to rediscover it.",
            cmd("find", search),
            f"Found: {match}\nGather maintenance context for {selection}.", cmd("context", selection),
        ),
        conversation(
            f"{family} we have notices from the architectural overview. List inspection problems.",
            cmd("issues"),
            f"One notice: {starter}\nGet the maintenance context for {policy}.",
            cmd("context", policy),
        ),
        conversation(
            f"{family} start with the actual changed files since apply.", cmd("changes"),
            f"The drift report includes: {changed}\nBefore touching the architecture, collect the local report brief for {report}.",
            cmd("context", report),
        ),
        conversation(
            f"{family} map the reported error to source: {case.diagnostic}", cmd("diagnose", case.diagnostic),
            f"The indicated function is at {location}. Read its implementation for correction.",
            cmd("read", location),
            f"Before changing the report, list existing test declarations for {report}.",
            cmd("tests", report),
        ),
        conversation(
            f"{family} check evidence for {report} before we decide it's ready.", cmd("evidence", report),
            f"Please locate the related test declarations for {report} so we can plan the next checks.",
            cmd("tests", report),
        ),
        conversation(
            f"{family} inspect the upstream chain for {selection}.", cmd("trace", selection),
            f"Now check who could be affected if {policy} changes, including transitive callers.",
            cmd("impact", policy),
        ),
    ]


def navigation_rows(binary: Path, case: Project, split: str) -> tuple[list[dict], int]:
    with tempfile.TemporaryDirectory() as directory:
        app = make_workspace(binary, Path(directory), case)
        run = Replay(binary, app)
        if split == "recovery":
            rows = recovery_rows(case, run)
            return rows, len(run.results)
        rows = []
        rng = random.Random(case.family)

        def ask(prompt: str, *args: str) -> None:
            run(*args)
            prefix = rng.choice((
                f"Project: {case.family} (generated checkout). ",
                f"Working inside the generated {case.family} app. ",
                f"In the current {case.family} project, ",
                f"Return one command only. Generated project: {case.family}. ",
            ))
            rows.append(conversation(prefix + prompt, cmd(*args)))

        for subject in subjects(case):
            for action, prompts in REQUESTS.items():
                variants = prompts[:-1] if split == "train" else prompts[-1:]
                for prompt in variants:
                    ask(prompt.format(description=subject.description, key=subject.key), action, subject.key)

        for names, prompts in grouped_reads(case):
            replay_grouped_read(run, names)
            for prompt in prompts[:-1] if split == "train" else prompts[-1:]:
                ask(prompt, "read", *names)

        for action, prompts in GLOBAL_REQUESTS.items():
            for prompt in prompts[:-1] if split == "train" else prompts[-1:]:
                ask(prompt, action)

        queries = {
            f"{case.record}": f"the main {case.record} record",
            f"{case.related}": f"uses of the linked {case.related} type",
            f"current {case.plural.replace('_', ' ')}": "the current revision selector",
            f"select {case.plural.replace('_', ' ')}": "the filtered search",
            f"{case.policy.replace('_', ' ')}": "the eligibility rule",
            f"{case.report.replace('_', ' ')}": "the business totals code",
            f"{case.amount.replace('_', ' ')}": "the per-record calculation",
            f"{case.family} totals": "the separate totals test file",
            "validate": "duplicate validation function names",
        }
        for query, purpose in queries.items():
            variants = (
                f"Locate project matches for '{query}' around {purpose}.",
                f"I have only these search words: '{query}'. Find relevant names and paths for {purpose}.",
                f"Search the current project for '{query}' so I can find {purpose}.",
                f"Retrieve matching source locations with the search terms '{query}' ({purpose}).",
            )
            for prompt in variants[:-1] if split == "train" else variants[-1:]:
                ask(prompt, "find", query)

        for diagnostic in (
            case.diagnostic,
            f"error[E0308]: expected u64, found bool --> {case.report_path}:4:5",
        ):
            for prompt in (
                f"Relate this diagnostic to the observed source entity: {diagnostic}",
                f"Given the diagnostic '{diagnostic}', locate its owning function and context.",
                f"A compiler message points at the quantity calculation: {diagnostic}. Map it to the file and symbol.",
                f"Use the location in '{diagnostic}' to locate the relevant project declaration.",
            )[:3 if split == "train" else 1]:
                ask(prompt, "diagnose", diagnostic)
        if split == "train":
            rows.extend(recovery_rows(case, run))
        return rows, len(run.results)


def native_handoffs(binary: Path, case: Handoff, split: str) -> list[dict]:
    """Recreate V3 handoff and recovery examples with actual native CLI feedback."""
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        plan = f"plans/{case.project} revision.toml"
        old = f"{case.project}_review"
        (root / "plans").mkdir()
        (root / "blueprint.toml").write_text(revision(case, old, False), encoding="utf-8")
        (root / plan).write_text(revision(case, case.operation, True), encoding="utf-8")
        run = Replay(binary, root)
        rows = []
        for action, roles in (("task", ("policy", "module")), ("show", ("service", "workflow"))):
            menu = run(action, "--plan", plan)
            missing = run(action, old, "--plan", plan, fails=True)
            conflict = run(action, case.operation, "--plan", plan, fails=True)
            inventory = "editable business assignments" if action == "task" else "generated API bindings"
            rows.append(conversation(
                f"The {case.project} handoff changed to '{plan}'. {missing}\nRefresh the {inventory}.",
                cmd(action, "--plan", plan),
            ))
            for role, need in zip(roles, (
                ("selection predicate", "reporting assignment") if action == "task"
                else ("direct slice-based service", "full workflow and adapter")
            ), strict=True):
                key = f"{role}.{case.operation}"
                preceding = f"{role}.{old}"
                if key not in menu or key not in conflict:
                    raise ValueError(f"binding {key} missing from menu or ambiguity")
                run(action, key, "--plan", plan)
                run(action, preceding)
                rows.append(conversation(
                    f"Read the '{plan}' handoff. What {inventory} are available?",
                    cmd(action, "--plan", plan),
                    f"Options include {key}. I need the {need} for {case.operation} in '{plan}'.",
                    cmd(action, key, "--plan", plan),
                ))
                rows.append(conversation(
                    f"{case.project} has this ambiguous lookup in '{plan}': {conflict}\nChoose the {need}.",
                    cmd(action, key, "--plan", plan),
                ))
                if split == "train":
                    for request in (
                        f"Before comparing '{plan}', inspect the old {need} {preceding} in blueprint.toml.",
                        f"Open the {need} from the default blueprint for {case.project}; use {preceding}.",
                        f"The revised plan moved {preceding}. Review the original in blueprint.toml.",
                    ):
                        rows.append(conversation(request, cmd(action, preceding)))
        return rows


def source_rows(source: Path, split: str) -> list[dict]:
    if split == "recovery":
        return []
    path = source / f"{split}.jsonl"
    if not path.is_file():
        path = source / "evaluation" / path.name
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        messages = row["messages"]
        if any(
            text["role"] == "assistant" and (
                not text["content"].startswith(("flatcode ", "cargo "))
                or shlex.split(text["content"])[:2] in [
                    ["flatcode", alias] for alias in ("tasks", "inspect", "preview", "generate")
                ]
            )
            for text in messages
        ):
            raise ValueError(f"{path}: expected native canonical command targets")
        for message in messages:
            if message["role"] == "user" and message["content"].startswith("Flatcode guide:"):
                _, _, rest = message["content"].partition("\n")
                message["content"] = GUIDE + "\n" + rest
        rows.append({"messages": messages})
    return rows


def audit_dataset(dataset: Path) -> dict[str, int]:
    """Check every target and detect leakage across all dataset splits without execution."""
    conversations = set()
    first_prompts = {}
    answers = {}
    counts = {}
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve(strict=True)
        for split in ("train", "valid", "test", "challenge", "recovery"):
            path = dataset / f"{split}.jsonl"
            if not path.is_file():
                path = dataset / "evaluation" / path.name
            count = 0
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                where = f"{path}:{number}"
                messages = json.loads(line)["messages"]
                key = tuple(" ".join(m["content"].casefold().split()) for m in messages)
                if key in conversations:
                    raise ValueError(f"{where}: repeated conversation")
                conversations.add(key)
                if not messages or len(messages) % 2:
                    raise ValueError(f"{where}: incomplete user/assistant conversation")
                previous_split = first_prompts.setdefault(key[0], split)
                if previous_split != split:
                    raise ValueError(f"{where}: initial prompt also occurs in {previous_split}")
                for user, assistant in zip(messages[::2], messages[1::2], strict=True):
                    if (user["role"], assistant["role"]) != ("user", "assistant"):
                        raise ValueError(f"{where}: expected alternating roles")
                    prompt = " ".join(user["content"].casefold().split())
                    target = assistant["content"]
                    if len(target.splitlines()) != 1 or "\0" in target:
                        raise ValueError(f"{where}: expected a single command")
                    args = tuple(shlex.split(target))
                    _requires_approval(root, args)
                    previous = answers.setdefault(prompt, (args, split))
                    if previous[0] != args:
                        raise ValueError(f"{where}: conflicting targets for the same prompt in {previous[1]}")
                    if previous[1] != split:
                        raise ValueError(f"{where}: user prompt also occurs in {previous[1]}")
                count += 1
            counts[split] = count
    return counts


def build(source: Path, destination: Path, binary: Path, workers: int = 4) -> None:
    if destination.exists():
        raise FileExistsError(destination)
    if workers < 1:
        raise ValueError("workers must be positive")
    projects = [case.family for cases in CASES.values() for case in cases]
    if len(set(projects)) != len(projects):
        raise ValueError("navigation project family repeated across splits")
    seen = set()
    index = []
    summary = {}
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp, ThreadPoolExecutor(workers) as pool:
        output = Path(tmp)
        (output / "evaluation").mkdir()
        for split in ("train", "valid", "test", "challenge", "recovery"):
            baseline = source_rows(source, split)
            rows = [(row, None) for row in baseline]
            replayed = 0
            navigation = 0
            cases = CASES[split]
            for case, result in zip(cases, pool.map(partial(navigation_rows, binary, split=split), cases), strict=True):
                examples, count = result
                replayed += count
                navigation += len(examples)
                rows.extend((row, case.family) for row in examples)
                print(split, case.family, len(examples), "conversations;", count, "replayed commands", flush=True)
            handoffs = []
            if split in ("train", "recovery"):
                for case in HANDOFFS["train" if split == "train" else "challenge"]:
                    handoffs.extend(native_handoffs(binary, case, split))
                rows.extend((row, None) for row in handoffs)
            random.Random(42).shuffle(rows)
            folder = output if split in ("train", "valid") else output / "evaluation"
            actions = Counter()
            with (folder / f"{split}.jsonl").open("w", encoding="utf-8") as stream:
                for number, (row, family) in enumerate(rows, 1):
                    # Include the feedback and target in the key so independent
                    # recovery branches can start from the same initial request.
                    key = tuple(" ".join(m["content"].casefold().split()) for m in row["messages"])
                    if key in seen:
                        raise ValueError(f"duplicate conversation: {key}")
                    seen.add(key)
                    command = shlex.split(row["messages"][-1]["content"])
                    if len(command) < 2:
                        raise ValueError(f"invalid target {command}")
                    actions[command[1]] += 1
                    if family is not None and folder != output:
                        index.append({"split": split, "row": number, "family": family, "state": "local_edits"})
                    print(json.dumps(row, ensure_ascii=False), file=stream)
            summary[split] = {
                "rows": len(rows),
                "original": len(baseline),
                "native_handoffs": len(handoffs),
                "navigation": navigation,
                "distinct_navigation_replays": replayed,
                "navigation_families": [case.family for case in cases],
                "final_actions": dict(actions),
            }
            print(split, summary[split], flush=True)
        with (output / "evaluation/navigation-index.jsonl").open("w", encoding="utf-8") as stream:
            for item in index:
                print(json.dumps(item), file=stream)
        (output / "manifest.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
        audit_dataset(output)
        output.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--binary", type=Path, default=Path("target/debug/flatcode"))
    parser.add_argument("--workers", type=int, default=4)
    args = parser.parse_args()
    build(args.source, args.destination, args.binary.resolve(strict=True), args.workers)

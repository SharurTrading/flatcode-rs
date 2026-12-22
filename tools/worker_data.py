"""Build a separate worker trial from an existing replayed Flatcode tool dataset."""

from __future__ import annotations

import argparse
import json
import random
import shlex
import tempfile
from pathlib import Path

if __package__:
    from .tool_handoffs import HANDOFFS, Handoff, revision
    from .worker_trial import GUIDE, engine_args, run_turn
else:
    from tool_handoffs import HANDOFFS, Handoff, revision
    from worker_trial import GUIDE, engine_args, run_turn


def worker_command(text: str) -> str:
    args = tuple(shlex.split(text))
    match args:
        case ("flatcode", "task", *rest):
            proposal = ("flatcode", "tasks", *rest)
        case ("flatcode", "show", *rest):
            proposal = ("flatcode", "inspect", *rest)
        case ("flatcode", "apply", *rest, "--preview"):
            proposal = ("flatcode", "preview", *rest)
        case ("flatcode", "apply", *rest):
            proposal = ("flatcode", "generate", *rest)
        case _:
            proposal = args
    if engine_args(proposal) != args:
        raise ValueError(f"changed the original action for {text}")
    return shlex.join(proposal)


def conversation(*turns: str) -> dict:
    return {
        "messages": [
            {"role": "user" if i % 2 == 0 else "assistant", "content": turn} for i, turn in enumerate(turns)
        ]
    }


def translate(row: dict) -> dict:
    user, assistant = row["messages"]
    prompt = user["content"]
    if prompt.startswith("Flatcode guide:"):
        prompt = GUIDE + "\n" + prompt.split("\n", 1)[1]
    return conversation(prompt, worker_command(assistant["content"]))


def handoff_rows(binary: Path, root: Path, case: Handoff, index: int, split: str) -> list[dict]:
    project, _, _, name = case
    plan = f"plans/{project} v2.toml" if index % 2 else f"plans/{name}.toml"
    old = f"{project}_review"
    (root / "plans").mkdir()
    (root / "blueprint.toml").write_text(revision(case, old, index % 2 == 0))
    (root / plan).write_text(revision(case, name, index % 2 == 1))
    rows = []

    def check(command: str, code: int = 0) -> str:
        result = run_turn(binary, root, command)
        if result.returncode != code:
            raise ValueError(f"{command} failed replay: {result.stderr}")
        return (result.stderr if code else result.stdout).strip()

    for action, roles in (("tasks", ("policy", "module")), ("inspect", ("workflow", "service"))):
        available = shlex.join(["flatcode", action, "--plan", plan])
        menu = check(available)
        conflict = check(shlex.join(["flatcode", action, name, "--plan", plan]), 1)
        missing = check(shlex.join(["flatcode", action, old, "--plan", plan]), 1)
        if json.loads(missing) != {"error": "unknown", "name": old}:
            raise ValueError(missing)
        if set(json.loads(conflict)["choices"]) != {f"{role}.{name}" for role in roles}:
            raise ValueError(conflict)
        inventory = "editable assignments" if action == "tasks" else "generated API names"
        if split == "train":
            rows.append(
                conversation(
                    f"Use '{plan}'. The lookup returned {missing}\nRefresh the {inventory}.", available
                )
            )
        else:
            rows.append(conversation(f"{missing}\nWhat {inventory} are there now in '{plan}'?", available))
        for role in roles:
            key = f"{role}.{name}"
            answer = shlex.join(["flatcode", action, key, "--plan", plan])
            if key not in json.loads(menu)["names"] or not check(answer):
                raise ValueError(f"missing binding {key}")
            requests = {
                "policy": ("the inclusion condition", "the rule that decides who gets through"),
                "module": ("the report calculation", "the expected totals for an empty input"),
                "workflow": (
                    "the entire pipeline with its source",
                    "the orchestrator returning a combined view",
                ),
                "service": ("the standalone call on a slice", "the one step I can call with records in hand"),
            }
            need = requests[role][int(split != "train")]
            if split == "train":
                first = f"Use '{plan}'. Before investigating {need}, list the {inventory}."
                followup = f"Find {need} for {name} in that plan."
            else:
                first = f"Working in '{plan}', what {inventory} exist? I'll pick {need} next."
                followup = f"From those options, open {need} under {name}."
            rows.append(conversation(first, available, f"Result: {menu}\n{followup}", answer))
            if split != "train":
                rows.append(conversation(f"From '{plan}' I got {conflict}\nChoose {need}.", answer))
                continue
            rows.append(
                conversation(
                    f"Plan '{plan}'. Looking up {name} returned {conflict}\nRetry for {need}.", answer
                )
            )
            prior = shlex.join(["flatcode", action, f"{role}.{old}"])
            if not check(prior):
                raise ValueError(prior)
            for request in (
                f"I'm checking an older version of {project}. In blueprint.toml, look up {need} for {old}.",
                f"Before comparing '{plan}' to blueprint.toml, read the original {old} {role} in blueprint.toml.",
                f"Review the old {role} called {old}. Use blueprint.toml. Leave the project untouched.",
            ):
                rows.append(conversation(request, prior))
    return rows


def build(source: Path, destination: Path, binary: Path) -> None:
    if destination.exists():
        raise FileExistsError(destination)
    questions = set()
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        output = Path(tmp)
        (output / "evaluation").mkdir()
        for split in ("train", "valid", "test", "challenge", "recovery"):
            rows = []
            if split != "recovery":
                path = source / f"{split}.jsonl"
                if not path.exists():
                    path = source / "evaluation" / path.name
                rows = [translate(json.loads(line)) for line in path.read_text().splitlines()]
            if split in ("train", "recovery"):
                cases = HANDOFFS["train" if split == "train" else "challenge"]
                for index, case in enumerate(cases):
                    with tempfile.TemporaryDirectory() as project:
                        rows.extend(handoff_rows(binary, Path(project), case, index, split))
            if split == "train":
                random.Random(42).shuffle(rows)
            folder = output if split in ("train", "valid") else output / "evaluation"
            with (folder / f"{split}.jsonl").open("w", encoding="utf-8") as stream:
                for row in rows:
                    question = " ".join(row["messages"][0]["content"].casefold().split())
                    if question in questions:
                        raise ValueError(f"duplicate prompt {question}")
                    questions.add(question)
                    print(json.dumps(row, ensure_ascii=False), file=stream)
            print(split, len(rows), flush=True)
        output.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--binary", type=Path, default=Path("target/debug/flatcode"))
    args = parser.parse_args()
    build(args.source, args.destination, args.binary.resolve(strict=True))

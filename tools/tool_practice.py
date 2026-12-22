"""Contrast nearby decisions using only commands already replayed in the same project."""

from __future__ import annotations

import random
import shlex
from collections import defaultdict

# The last two questions in each group are reserved for validation and a fresh challenge.
QUESTIONS = {
    "preview": (
        "What would change in {out} if I used {plan}? Don't touch any files.",
        "Put the update to {out} from {plan} on hold. Just show the diff.",
        "I haven't signed off on {plan} yet. Check its impact on {out} without saving.",
        "Looks good so far. One last dry run of {plan} against {out} before we commit.",
        "The folder {out} must stay as it is. Estimate the changes from {plan}.",
        "I'm deciding whether to roll out {plan}. Which paths in {out} would be affected? Hands off for now.",
    ),
    "write": (
        "The diff from {plan} looks right. Go ahead and update {out}.",
        "Create the project in {out} using {plan}. You have approval to write.",
        "I approved {plan}. Make those changes in {out} now.",
        "We already checked the proposed changes. Write {plan} into {out} and run the scaffold checks.",
        "Sign-off is in. Generate the files for {out} using {plan}.",
        "Ship the reviewed design in {plan} to {out}. I want the files on disk this time.",
    ),
    "tasks": (
        "I'm ready to code. What's ours to implement?",
        "The old assignment isn't there anymore. List the ones I can take on.",
        "Give me the editable parts of this project.",
        "Which bits does the scaffold leave for me?",
        "I'm splitting up the manual work. Enumerate the jobs for our developers.",
    ),
    "bindings": (
        "Which generated calls and types can I reuse?",
        "A binding was renamed. Refresh the inventory before picking one.",
        "Give me the public symbols supplied by this plan.",
        "Can I get a directory of the generated interfaces?",
        "The old entry in my notes is stale. What does the generated code expose now?",
    ),
    "main": (
        "Where do I connect the executable?",
        "Read the assignment for wiring up the binary.",
        "I'm implementing main. What work is mine?",
        "Find the brief for the application's starting point.",
        "Who's responsible for joining up the inputs at startup? Open that assignment.",
    ),
    "policy": (
        "Check the decision rule for {name}. Which items are eligible?",
        "I got the report instead of the filter. Open the predicate brief for {name}.",
        "What condition should I implement in the {name} policy?",
        "Find where {name} says yes or no to an incoming record.",
        "I'm changing who gets through {name}. Bring me the gatekeeper's instructions.",
    ),
    "module": (
        "What checks must my {name} calculation pass?",
        "I opened the predicate by mistake. I need the {name} business module instead.",
        "Which file holds my report logic for {name}, and what's expected there?",
        "Show the required outcome for the {name} module when there are no items.",
        "I'm writing the totals part of {name}. Pull up its acceptance criteria.",
    ),
    "record": (
        "Which fields are already on {name}?",
        "I was about to define {name} again. Look up its type first.",
        "How do I import the existing {name} data structure?",
        "Check the shape of a single {name} before I map it.",
        "Can we carry a {name} through here as is? Fetch its field definitions.",
    ),
    "workflow": (
        "How do I run {name} end to end?",
        "I got the individual service. Show me the {name} workflow with its adapter instead.",
        "What do I pass as the record source to the {name} pipeline?",
        "Open the call that orchestrates all the steps of {name}.",
        "I need the combined output of {name}. How do I connect its input provider?",
    ),
    "service": (
        "How do I invoke the {name} service directly?",
        "The workflow was the wrong result. Find the lower level {name} function.",
        "Which arguments go into the generated service called {name}?",
        "Look at {name} in isolation. I only need the one service signature.",
        "I have a slice ready and want to bypass the wrapper. Show the direct call to {name}.",
    ),
    "factory": (
        "How do I construct {name}?",
        "What's the queue size configured for {name}?",
        "Find the failure cases for the {name} factory.",
        "How much can {name} hold before it fills up?",
        "Look up the constructor of {name} so I can handle its error.",
    ),
    "help": (
        "Give me an editable starter plan.",
        "Print a sample TOML design I can adapt.",
        "How do I get a complete example blueprint?",
        "I'm staring at a blank file. Show me the built-in starting design.",
    ),
    "capabilities": (
        "What blueprint options does this compiler support? JSON please.",
        "Fetch the machine-readable list of legal design patterns and field types.",
        "I need the schema vocabulary for a plan editor in JSON.",
        "My design uses an unsupported type. Get the compiler's dictionary of accepted terms.",
    ),
    "version": (
        "Which release of Flatcode is installed?",
        "Check the Flatcode version for my bug report.",
        "What's the local Flatcode build number?",
        "I need to reproduce this on another laptop. Identify the installed Flatcode release.",
    ),
    "test": (
        "Run Cargo tests and insist on the current lockfile.",
        "Test this Rust project with locked dependencies.",
        "Exercise the suite without letting Cargo update the lock.",
        "Run the tests here. Reject dependency drift from Cargo.lock.",
    ),
    "fmt": (
        "See if rustfmt would change anything across the workspace. Don't fix it.",
        "Check formatting in all crates without saving changes.",
        "Report style differences across every package, leaving the files alone.",
        "Would the workspace pass Rust formatting as checked in? Only inspect.",
    ),
    "clippy": (
        "Run Clippy on every target with the lock fixed and warnings denied.",
        "Lint the entire project including tests. Fail on warnings or a changed lockfile.",
        "Use strict Cargo linting for all targets with pinned dependencies.",
        "Run Clippy with every target enabled. Both warnings and lockfile changes must fail.",
    ),
    "print": (
        "Print '{query}' so I can review it before choosing a filename.",
        "I need the Rust for '{query}' on stdout only.",
        "Let me inspect '{query}' without adding a file.",
        "Show me the implementation of '{query}' here in the terminal.",
    ),
    "export": (
        "Write just the Rust for '{query}' to {out}.",
        "Save the standalone '{query}' in a new file at {out}.",
        "Add '{query}' as a single source file named {out}.",
        "I picked {out} as the destination. Put '{query}' there on its own.",
    ),
    "retry": (
        "The export failed because {old} exists. Save '{query}' at {out} instead.",
        "Don't overwrite {old}. Retry '{query}' using the new path {out}.",
        "I need to keep {old}. Send '{query}' to {out} in one piece.",
        "That name was taken. Leave {old} in place and put '{query}' into {out}, spaces included.",
    ),
}


def request_fields(args: list[str], kinds: dict[str, str]) -> tuple[str, dict[str, str]]:
    _, action, *rest = args
    if action in ("task", "show"):
        plan = "blueprint.toml"
        if rest[-2:-1] == ["--plan"]:
            plan = rest[-1]
            rest = rest[:-2]
        if not rest:
            return ("tasks" if action == "task" else "bindings"), {"plan": plan}
        kind, dot, name = rest[0].partition(".")
        if not dot:
            name = kind
            kind = kinds[name]
        return kind, {"name": name, "plan": plan}
    if action == "apply" and len(rest) > 1:
        return ("preview" if "--preview" in rest else "write"), {"plan": rest[0], "out": rest[2]}
    if action == "get":
        if len(rest) == 1:
            return "print", {"query": rest[0]}
        out = rest[-1]
        old = "src/" + out.split("/")[-1]
        return ("retry" if out != old else "export"), {"query": rest[0], "old": old, "out": out}
    return (rest[0] if action == "apply" else action).removeprefix("--"), {}


def practice(
    project: str, split: str, examples: list[tuple[str, str]], kinds: dict[str, str]
) -> list[tuple[str, str]]:
    if split == "test":
        return examples
    rows = examples.copy() if split == "train" else []
    commands = list(dict.fromkeys(command for _, command in examples))
    menus = defaultdict(list)
    for command in commands:
        args = shlex.split(command)
        if args[1] in ("task", "show") and len(args) > 2 and "." in args[2]:
            plan = args[-1] if "--plan" in args else "blueprint.toml"
            menus[plan].append(args[2])

    rng = random.Random(project)
    for menu in menus.values():
        rng.shuffle(menu)
    for command in commands:
        args = shlex.split(command)
        kind, fields = request_fields(args, kinds)
        if kind in ("preview", "write"):
            plan, out = fields["plan"], fields["out"]
            stem, preview, write = {
                "train": (
                    f"Use '{plan}' for '{out}'.",
                    "We reviewed the plan. Wait for my approval and show the changes only.",
                    "We reviewed the plan. You have my approval to write the changes now.",
                ),
                "valid": (
                    f"I'm ready to review '{out}' against '{plan}'.",
                    "Hold off on saving. List the proposed file changes.",
                    "I accept the proposed file changes. Save them.",
                ),
                "challenge": (
                    f"Earlier I said to regenerate '{out}' with '{plan}'.",
                    "Cancel that instruction. Simulate it and leave my files alone.",
                    "That instruction still stands. Apply it now.",
                ),
            }[split]
            rows.append((f"{stem} {preview if kind == 'preview' else write}", command))
        choices = QUESTIONS[kind]
        if split == "train":
            prompts = rng.sample(choices[:-2], 2)
        else:
            prompts = [choices[{"valid": -2, "challenge": -1}[split]]]
        for index, prompt in enumerate(prompts):
            request = prompt.format(**fields)
            if args[1] in ("task", "show"):
                plan = fields["plan"]
                if len(args) > 2 and "." in args[2]:
                    request = f"Available: {', '.join(menus[plan])}.\n{request}"
                request = f"Use '{plan}'. {request}"
            context = f"Project {project}."
            if args[0] == "cargo":
                context = f"Inside the trusted {project} project."
            if split == "train" and index:
                question = f"{request} ({context})" if rng.randrange(2) else f"{context} {request}"
                if rng.randrange(3) == 0:
                    question = (
                        "Flatcode guide: task for assignments, show for generated symbols, "
                        "apply for projects, get for one feature. Use Cargo for project checks.\n" + question
                    )
            elif split == "challenge":
                question = f"{request}\n{context}"
            else:
                question = f"Return one command only. {context} {request}"
            rows.append((question, command))
    return rows

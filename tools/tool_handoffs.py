"""Rehearse changes to real blueprints while keeping the model's targets command-only."""

from __future__ import annotations

import random
import shlex
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple


class Handoff(NamedTuple):
    project: str
    record: str
    related: str
    operation: str


HANDOFFS = {
    "train": [
        Handoff("ferry", "Sailing", "Passenger", "boarding"),
        Handoff("laundry", "Garment", "Basket", "sorting"),
        Handoff("cinema", "Screening", "Ticket", "admission"),
        Handoff("hotel", "Reservation", "Guest", "check_in"),
        Handoff("arena", "Matchup", "Team", "seeding"),
        Handoff("excavation", "Artifact", "Trench", "dating"),
        Handoff("trailhead", "Trail", "Ranger", "access"),
        Handoff("ceramics", "Vase", "Pigment", "glazing"),
        Handoff("fishery", "Catch", "Vessel", "landing"),
        Handoff("courier", "Parcel", "Locker", "collection_run"),
        Handoff("ranch", "Herd", "Pasture", "grazing"),
        Handoff("mill", "Timber", "Blade", "cutting"),
        Handoff("planetarium", "Session", "Guide", "projection"),
        Handoff("shelter", "Animal", "Carer", "placement"),
        Handoff("rehearsal", "Score", "Performer", "casting"),
        Handoff("brewery", "Cask", "Recipe", "tasting"),
        Handoff("bookshop", "Edition", "Author", "stocking"),
        Handoff("gallery", "Painting", "Artist", "hanging"),
        Handoff("lodge", "Cabin", "Visitor", "allocation"),
        Handoff("forestry", "Tree", "Plot", "thinning"),
    ],
    "valid": [
        Handoff("tannery", "Hide", "Drum", "curing"),
        Handoff("pottery", "Bowl", "Mould", "shaping"),
        Handoff("butterfly", "Cocoon", "Habitat", "emergence"),
        Handoff("cartography", "MapSheet", "Surveyor", "mapping"),
    ],
    "challenge": [
        Handoff("concert", "Concert", "Musician", "booking"),
        Handoff("clinic", "Visit", "Patient", "triage"),
    ],
    "test": [
        Handoff("newsroom", "Story", "Reporter", "publication"),
        Handoff("foundry", "Casting", "Alloy", "pouring"),
        Handoff("regatta", "Boat", "Skipper", "qualification"),
        Handoff("botanic", "Specimen", "Garden", "propagation"),
    ],
}


def revision(case: Handoff, name: str, schedule: bool) -> str:
    project, record, related, _ = case
    operation = (
        'pattern = "schedule", requires = "inputs"' if schedule else 'pattern = "search", text = ["title"]'
    )
    return f'''project = "{project}"
architecture = "onion"

[records.{record}]
id = "u64"
revision = "u64"
title = "text"
inputs = "ids"

[records.{related}]
id = "u64"
reference = "text"

[workflows.{name}]
record = "{record}"
source = "{record}Book"
result = "{record}View"
steps.latest_{project} = {{ pattern = "latest" }}
steps.{name} = {{ {operation}, from = "latest_{project}", policy = "{name}" }}

[services.by_{project}_id]
record = "{related}"
pattern = "lookup"

[policies.{name}]
input = "{record}"
intent = "Only include entries with a nonempty title."

[contracts.{name}]
responsibility = "Report {name.replace("_", " ")} totals."
checks.empty = {{ kind = "unit", ensures = "An empty report has zero entries." }}

[factories.queue_{project}]
record = "{related}"
pattern = "bounded_queue"
capacity = 12
'''


def snapshot(root: Path) -> dict[Path, bytes]:
    return {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}


def changes(case: Handoff, index: int, split: str, root: Path, run: Callable) -> list[tuple[str, str]]:
    """Exercise two versions in one workspace. No tool output is interpolated into prompts."""
    project, record, related, name = case
    old = f"{project}_review"
    plan = f"plans/{project} v2.toml" if index % 2 else f"plans/{name}.toml"
    app = f"{project} client" if index % 3 else f"{project}_cli"
    (root / "plans").mkdir()
    (root / "blueprint.toml").write_text(revision(case, old, index % 2 == 0))
    (root / plan).write_text(revision(case, name, index % 2 == 1))
    rng = random.Random(project)
    rows = []

    def ask(first: str, second: str, test: str, args: list[str], expected: str) -> None:
        message = test if split == "test" else rng.choice((first, second))
        if expected not in run(["flatcode", *args]):
            raise ValueError(f"{project}: {args} did not return {expected!r}")
        rows.append(("Return one command only. " + message, shlex.join(["flatcode", *args])))

    def inspect(action: str, key: str, expected: str, first: str, second: str, test: str) -> None:
        prefix = f"Use '{plan}'. "
        args = [action, *([key] if key else []), "--plan", plan]
        ask(prefix + first, prefix + second, prefix + test, args, expected)

    ask(
        f"For {project}, get the editable TOML starter.",
        f"Show a sample input plan for {project}.",
        f"We need a template to begin designing {project}. Print the built-in blueprint.",
        ["apply", "--help"],
        "architecture =",
    )
    ask(
        f"Which Flatcode version will generate {project}?",
        f"Show the installed Flatcode version for {project}.",
        f"The {project} bug report needs the compiler version. Identify this Flatcode build.",
        ["--version"],
        "flatcode ",
    )
    ask(
        f"Read the {record} schema in blueprint.toml.",
        f"Inspect the original {project} plan's {record} type.",
        f"In the default design, what fields can I use on {record}?",
        ["show", record],
        "revision: u64",
    )
    ask(
        f"List the original tasks for {project} in blueprint.toml.",
        f"Get {project}'s default list of business files.",
        f"Which assignments existed in {project} before we switched away from blueprint.toml?",
        ["task"],
        f"module.{old}",
    )
    ask(
        f"Get the old policy for {old} from blueprint.toml.",
        f"Inspect policy.{old} in the default plan.",
        f"Open the eligibility assignment named {old} before the rename. Use blueprint.toml.",
        ["task", f"policy.{old}"],
        f"src/policies/{old}.rs",
    )

    ask(
        f"Use blueprint.toml and inspect the {old} workflow, before the switch to '{plan}'.",
        f"Find the adapter for workflow.{old} in the default blueprint. Ignore '{plan}'.",
        f"Compare versions, starting with the original {old} workflow in blueprint.toml.",
        ["show", f"workflow.{old}"],
        f"Memory{record}Book",
    )
    ask(
        f"Use blueprint.toml and inspect the {old} service, before the switch to '{plan}'.",
        f"Find the direct call for service.{old} in the default blueprint. Ignore '{plan}'.",
        f"Compare versions, starting with the original {old} service in blueprint.toml.",
        ["show", f"service.{old}"],
        f"::services::{old}(",
    )

    # Both meanings are valid. A bare name must fail before we teach a qualified retry.
    for action, choices in (("task", ("module", "policy")), ("show", ("workflow", "service"))):
        for key, reason in ((old, "unknown name"), (name, "ambiguous name")):
            error = run(["flatcode", action, key, "--plan", plan], fails=True)
            if reason not in error or (key == name and not all(f"{c}.{name}" in error for c in choices)):
                raise ValueError(error)
    inspect(
        "task",
        "",
        f"policy.{name}",
        f"The {old} task disappeared. List current assignments.",
        f"I can't find the old {old} business module. Enumerate editable units.",
        f"{old} was retired. Find valid business targets without guessing its new name.",
    )
    inspect(
        "show",
        "",
        f"workflow.{name}",
        f"The binding {old} no longer resolves. List the API.",
        f"The adapter for {old} was renamed. What are the new generated names?",
        f"A caller still references {old}. Inventory the available bindings first.",
    )

    policy, module = f"policy.{name}", f"module.{name}"
    service, flow = f"service.{name}", f"workflow.{name}"
    inspect(
        "task",
        policy,
        f"src/policies/{name}.rs",
        f"Ambiguous: {module} or {policy}. Retry for the predicate.",
        f"Both a policy and a module are called {name}. I own the policy.",
        f"The business module and selection gate share the name {name}. Which records qualify?",
    )
    inspect(
        "task",
        module,
        f"src/{name}.rs",
        f"Ambiguous: {policy} or {module}. Retry for the totals report.",
        f"Both a policy and a module are called {name}. I own the module.",
        f"The business module and selection gate share the name {name}. What must the report guarantee?",
    )
    inspect(
        "show",
        service,
        f"::services::{name}(",
        f"Ambiguous: {flow} or {service}. Inspect the service.",
        f"Look up the {name} service without the workflow wrapper.",
        f"Two calls share the name {name}. Which takes a slice directly?",
    )
    inspect(
        "show",
        flow,
        f"::workflows::{name}(",
        f"Ambiguous: {service} or {flow}. Inspect the workflow.",
        f"Look up the {name} workflow, including its adapter.",
        f"Two calls share the name {name}. Which takes the record source and returns the whole view?",
    )

    # Deliberately mix editable names with generated ones to test command selection.
    symbols = [
        flow,
        service,
        module,
        policy,
        f"record.{related}",
        f"record.{record}",
        f"service.latest_{project}",
        f"service.by_{project}_id",
        f"factory.queue_{project}",
    ]
    for action, key, expected, first, second, test in [
        (
            "task",
            module,
            "unit empty",
            "Read the expected result for an empty report.",
            "Locate the module's acceptance check.",
            "I need the edge case for the totals calculation.",
        ),
        (
            "task",
            policy,
            f"&{record}",
            "Who calls the eligibility rule?",
            "Get the business condition used by the filter.",
            "Which file owns the inclusion decision?",
        ),
        (
            "show",
            flow,
            f"Memory{record}Book",
            "Show the workflow adapter.",
            "Find the call wiring these services together.",
            "How do I supply a memory snapshot to the pipeline?",
        ),
        (
            "show",
            service,
            f"::services::{name}(",
            f"Inspect the {name} service.",
            f"Check the direct API for service {name}.",
            f"Skip the adapter and show the lower-level {name} call.",
        ),
        (
            "show",
            f"record.{related}",
            "reference: String",
            f"Check the fields on {related}.",
            f"Show the import for {related}.",
            f"Where does {related} come from? Show its data layout.",
        ),
        (
            "show",
            f"record.{record}",
            "inputs: Vec<u64>",
            f"Check the fields on {record}.",
            f"Show the import for {record}.",
            f"Where does {record} come from? Show its data layout.",
        ),
        (
            "show",
            f"service.latest_{project}",
            "highest revision",
            "Inspect the revision selector.",
            "What wins on tied revisions?",
            "How is the most recent version picked?",
        ),
        (
            "show",
            f"service.by_{project}_id",
            f"&[{related}]",
            f"Check lookup by ID for {related}.",
            "Inspect the ID lookup service.",
            f"How can I retrieve a {related} by its identifier?",
        ),
        (
            "show",
            f"factory.queue_{project}",
            "capacity 12",
            "Inspect the queue constructor.",
            "What capacity is configured?",
            "Which factory can create a buffer and what error can it return?",
        ),
    ]:
        rng.shuffle(symbols)
        context = "Available names:\n" + "\n".join(symbols) + "\n"
        inspect(action, key, expected, context + first, context + second, context + test)

    initial = ["apply", "blueprint.toml", "--out", app]
    updated = ["apply", plan, "--out", app]
    ask(
        f"Preview blueprint.toml in '{app}' without writing.",
        f"Dry run blueprint.toml against '{app}'.",
        f"What files would blueprint.toml add under '{app}'? Leave the folder absent.",
        [*initial, "--preview"],
        "Preview only",
    )
    target = root / app
    if target.exists():
        raise ValueError("initial preview created the application")
    ask(
        f"Create '{app}' from blueprint.toml.",
        f"Apply the original blueprint.toml to '{app}'.",
        f"Go ahead with the initial build of '{app}' using blueprint.toml.",
        initial,
        "tests passed.",
    )
    owned = target / "src/main.rs"
    original = owned.read_bytes() + b"\n// Local edit retained across regeneration.\n"
    owned.write_bytes(original)
    before = snapshot(target)
    ask(
        f"Preview '{plan}' on '{app}'. Keep the user's changes.",
        f"The replacement plan is '{plan}'. Show the diff for '{app}' before writing.",
        f"The architect proposed '{plan}' for '{app}'. Show the impact but wait for approval.",
        [*updated, "--preview"],
        f"src/policies/{name}.rs",
    )
    if before != snapshot(target):
        raise ValueError("preview modified the application")
    ask(
        f"Apply '{plan}' to '{app}' now. Preserve local edits.",
        f"Approved. Regenerate '{app}' from '{plan}' with fresh checks.",
        f"The review is complete. Bring '{app}' up to date with '{plan}'.",
        updated,
        "tests passed.",
    )
    if owned.read_bytes() != original or not (target / f"src/policies/{name}.rs").is_file():
        raise ValueError("application update did not preserve ownership")
    ask(
        f"Confirm '{app}' matches '{plan}' without running tests or writing.",
        f"After applying '{plan}', check for remaining changes in '{app}' read-only.",
        f"Is a further update to '{app}' from '{plan}' necessary? Inspect only.",
        [*updated, "--preview"],
        "no changes",
    )
    return rows


def renamed_plans(case: Handoff, root: Path, run: Callable) -> list[tuple[str, str]]:
    """Change both the plan path and the four-way name collision between assignments and calls."""
    project, record, related, _ = case
    slug = record.lower()
    designs = (
        (f"design/{slug} intake.toml", f"receive_{slug}"),
        (f"{project}-release.toml", f"{slug}_release"),
        (f"plans/v3/{project}.toml", f"audit_{project}"),
    )
    rows = []
    for index, (plan, name) in enumerate(designs):
        (root / plan).parent.mkdir(parents=True, exist_ok=True)
        (root / plan).write_text(revision(case, name, index != 1))
        scope = (
            f"Working from '{plan}'.",
            f"Discard the default design and read {plan}.",
            f"The architect moved the plan to {plan}.",
        )[index]

        def ask(action: str, symbol: str, expected: str, request: str) -> None:
            args = ["flatcode", action, *([symbol] if symbol else []), "--plan", plan]
            if expected not in run(args):
                raise ValueError(f"unexpected result for {args}")
            rows.append((f"Return one command only. {scope} {request}", shlex.join(args)))

        ask("task", "", f"module.{name}", "What's left to implement after regeneration?")
        ask("show", "", f"workflow.{name}", "Which bindings can I call after regeneration?")
        for action, first, second in (("task", "policy", "module"), ("show", "workflow", "service")):
            error = run(["flatcode", action, name, "--plan", plan], fails=True)
            if "ambiguous name" not in error or not all(
                f"{part}.{name}" in error for part in (first, second)
            ):
                raise ValueError(error)
        choices = f"Both policy.{name} and module.{name} exist."
        ask(
            "task",
            f"policy.{name}",
            f"src/policies/{name}.rs",
            f"{choices} I need the condition for inclusion.",
        )
        ask("task", f"module.{name}", f"src/{name}.rs", f"{choices} I need the calculation requirements.")
        calls = f"The name {name} matched a service and a workflow."
        ask("show", f"workflow.{name}", f"::workflows::{name}(", f"{calls} Get the orchestrator.")
        ask("show", f"service.{name}", f"::services::{name}(", f"{calls} Get the inner step.")
        ask("show", record, "revision: u64", f"Check the structure of {record} before I fill one out.")
        ask("show", related, "reference: String", f"Find the existing {related} type for my import.")
        ask("show", f"queue_{project}", "capacity 12", f"What's the maximum depth of queue_{project}?")
        ask("show", f"by_{project}_id", f"&[{related}]", f"What inputs does by_{project}_id require?")

        destination = f"builds/{slug} draft"
        preview = ["flatcode", "apply", plan, "--out", destination, "--preview"]
        if "Preview only" not in run(preview) or (root / destination).exists():
            raise ValueError("preview must leave the destination absent")
        request = (
            "Stop before writing. What would be created",
            "Wait for my go-ahead. What is the proposed diff",
            "Just a dry run. Can I see the proposed changes",
        )[index]
        rows.append((f"Return one command only. {scope} {request} in '{destination}'?", shlex.join(preview)))
    return rows

"""Train-only scenario prompts backed exclusively by the project's replayed commands."""

from __future__ import annotations

import random
import shlex
from collections import defaultdict
from dataclasses import dataclass

if __package__:
    from .tool_practice import request_fields
else:
    from tool_practice import request_fields


# Each request is independently answerable. Corrections describe the requested next action.
QUESTIONS = {
    "tasks": (
        "We have two developers joining tomorrow. Pull up the inventory of responsibilities that still need business logic.",
        "I have the generated signatures already. Where can the team contribute implementation work?",
        "Before assigning files in the sprint, enumerate the implementation briefs.",
        "Which tasks come from the design and need a human or agent implementation? No code generation yet.",
        "I want to divide the remaining coding work among people. Give me its assignment list from the plan.",
        "What's the scope of the hand-written portion? List its assignments, then we'll choose one.",
        "Before we underestimate this migration, find every owned implementation unit the architect specified.",
        "We're budgeting developer time. Inventory the editable units in the blueprint.",
        "Nothing to implement just yet. Show the handoff list so we can choose the next job.",
    ),
    "bindings": (
        "We should avoid duplicating generated functionality. Get the inventory of types, factories and executable calls.",
        "I have the list of coding assignments in front of me. Now I need the names of the things they're allowed to reuse.",
        "Refresh the public binding index so I can select an existing callable.",
        "Before choosing dependencies for the handwritten files, enumerate the names the blueprint provides.",
        "I don't trust the symbol list in the old README. Ask the engine for all the generated API names.",
        "A teammate wants to write a utility that may already exist here. Get a full inventory of generated bindings first.",
        "Which symbols from this plan are exposed to consumers? I need the inventory, not one function signature.",
        "Let's discover what the compiler supplies before we pick a particular type or function to inspect.",
        "Need the generated API index for this design, all entries.",
    ),
    "policy": (
        "A boundary case got included in the results. Before touching code, retrieve the inherited eligibility specification for {name}.",
        "We're discussing which entries count toward the result. Open {name}'s decision-rule assignment and its required inputs.",
        "I need to implement the boolean business decision in {name}. What must that predicate satisfy?",
        "The report should use the existing inclusion rule. Retrieve the implementation brief that owns {name}'s eligibility decision.",
        "Someone asked me to change a filter. I need the policy contract for {name} before editing the predicate.",
        "What does the architect expect the hand-written rule {name} to decide? Include its caller context.",
        "There's a question about why a record is allowed through. Look up the editable rule {name} and its file assignment.",
        "Get the selection predicate brief for {name}; file and inputs please.",
        "The generated service calls a business rule. Find the requirements of the {name} rule I need to implement.",
    ),
    "module": (
        "Before implementing {name}'s arithmetic, retrieve the protected acceptance requirements for that business file.",
        "The aggregate report is returning a bad total. Find the assignment which describes the expected behavior of {name}.",
        "We've agreed to review the empty-input behavior of {name}. Fetch the editable calculation unit's contract.",
        "I'm writing report logic for {name} and need its file responsibility plus the assigned acceptance checks.",
        "Get the specification for the application-owned code in {name}. I'm looking for the calculation requirements.",
        "The developer implementing {name}'s results needs the required checks before writing the module. Pull up that brief.",
        "There's business arithmetic still to implement under {name}. Find the instructions, including the empty case.",
        "Need the report module assignment for {name}, especially its acceptance obligations.",
        "I want to hand {name}'s calculation to a developer. Retrieve the plan's instructions for that module.",
    ),
    "main": (
        "We're connecting the generated components to a binary. Find the application-owned startup assignment.",
        "Before implementing CLI startup, retrieve the architect's instructions for the entry point.",
        "I have the individual business tasks, but I need to wire the program. Pull up the assignment for main.",
        "Which work belongs at src/main.rs? Retrieve its task brief rather than generating the project.",
        "I'm writing the executable glue. Find the requirements delegated to main.",
        "Open the implementation brief for startup, including where I should put the wiring code.",
        "Need the top-level executable assignment; main is the file I own.",
        "The generated project has an entry point placeholder. What does the blueprint require me to do there?",
    ),
    "record": (
        "I'm mapping incoming values to {name}. Fetch its generated field names and types before I write that conversion.",
        "My integration code needs to consume the shared {name} struct. Get the import path and declaration through the engine.",
        "A conversion might be unnecessary if {name} already has the right shape. Inspect its generated data definition.",
        "The reviewer doesn't want a second definition of {name}. Look up the actual domain record supplied by the plan.",
        "Before using {name} in a signature, find exactly how the generator defines that record.",
        "I have data for one {name} instance. Which fields does the generated type expect me to populate?",
        "Our caller wants to import {name} without looking through generated source files. Retrieve its type binding.",
        "Need the struct layout for {name}, including the reusable import.",
        "Verify the shape of {name} against the blueprint so we don't invent our own record.",
    ),
    "workflow": (
        "The client needs a single entry point that coordinates the stages of {name}. Find its generated invocation and input provider.",
        "I'm new to this pipeline. Retrieve the API for the complete {name} run, including the source adapter and the aggregate output.",
        "Before wiring the executable, find how to call the orchestrated {name} sequence against a source of records.",
        "I need {name}'s combined view, including intermediate results. Inspect the enclosing workflow's generated interface.",
        "The lower-level calls are understood. I want to connect the source to the full {name} pipeline, so find that binding.",
        "Which adapter would I instantiate to exercise the entire {name} sequence in memory? Retrieve the workflow API.",
        "The consumer should use the architect's complete {name} operation and avoid reimplementing its ordering. Get that callable's signature.",
        "Need the full {name} pipeline entry point and adapter, end to end.",
        "I'm writing a caller that supplies a data source and receives a view. Open the generated workflow for {name}.",
    ),
    "service": (
        "My caller already has the records in a slice. Retrieve the invocation for the generated {name} step by itself.",
        "I want to test {name} as one operation before exercising the whole pipeline. Find the generated service signature.",
        "This path calls {name} directly on preloaded data. Retrieve its lower-level API and argument types.",
        "We are composing services ourselves in this caller. Find the callable for the individual step {name}.",
        "I have the entire workflow's interface. Now get the standalone generated operation named {name}.",
        "An adapter would load records again, which I don't need. Inspect {name}'s direct generated service for already-loaded records.",
        "How does a consumer invoke the {name} service apart from the orchestrator? Get that binding.",
        "Need args and return type for the single service step {name}.",
        "We're tracing one stage in isolation. Retrieve the generated service API for {name}.",
    ),
    "latest": (
        "Duplicates arrived with different revision numbers. Find how the generated {name} service chooses the surviving version.",
        "I want to collapse successive versions of the same record. Look up the existing revision-selection service {name}.",
        "Before writing deduplication code, inspect the generated most-recent-record operation {name}, including revision ties.",
        "I'm feeding a list containing historical records into a consumer. Fetch the callable {name} that picks current revisions.",
        "The caller needs the newest copy for each identifier. Retrieve the existing {name} selector's signature and selection behavior.",
        "Need the single stage {name} for choosing the highest revision. Get its generated binding.",
        "Two versions have the same ID. Inspect the rule the generated {name} operation uses to decide which record survives.",
        "We have old and new revisions mixed together. Retrieve the generated revision resolver {name} by its service key.",
    ),
    "lookup": (
        "I have an identifier and the associated records. Fetch the generated ID lookup API {name} before implementing another search.",
        "Our caller only needs the item for one ID. Look up the service {name}'s arguments and result type.",
        "We're adding a call site for direct identifier retrieval. Inspect the generated lookup {name} in the design.",
        "Which interface can retrieve a record by exact ID? Get the binding for {name}.",
        "Before using a hand-written map, find out how the existing {name} service handles identifier lookup.",
        "Need the direct ID-based retrieval call {name}, including the input record type.",
        "The client has a specific numerical identifier, not a text search. Get the {name} service definition.",
        "I want to resolve one ID against the loaded records. Pull up the existing {name} operation.",
    ),
    "search": (
        "Before designing another text filter, check which field and business rule the existing {name} service uses.",
        "The client has a search term and a source slice. Retrieve the {name} service interface and searchable fields.",
        "I'm adding the search box. Find the generated search operation {name} so I can send it the right arguments.",
        "I don't know whether {name} searches the display text or the identifier. Inspect the actual generated service binding.",
        "Need the existing text search call {name}, along with its inputs and return values.",
        "Look up the lower-level search signature for {name}; the rest of the workflow already works.",
        "The issue is about which text is searched. Fetch the generated interface for {name} before editing business code.",
        "I want to call the built-in query step {name} on my existing data slice. Get that service's signature.",
    ),
    "factory": (
        "The consumer needs to allocate a bounded buffer. Inspect {name}'s constructor so I can handle construction errors.",
        "Before writing the enqueue loop, find the factory {name}'s configured capacity and invocation.",
        "We need the initial queue object for the caller. Retrieve information on constructing {name} from the blueprint.",
        "The new logic shouldn't hard-code a buffer length. Inspect {name}'s existing generated factory.",
        "I want to reuse the engine-built bounded queue with the capacity from the plan. Get the {name} factory binding.",
        "Need the creation API for {name}; what limit and fallible result does that factory expose?",
        "A producer might eventually fill the buffer. Retrieve the constructor details for {name} and its configured limit.",
        "We're about to instantiate {name}. Find the generated factory's API and failure conditions first.",
    ),
    "preview": (
        "Before signing off, show what would happen to '{out}' if the engine used '{plan}'. Stop before it changes anything.",
        "We need to review the planned file operations for '{out}'. Use '{plan}' for the simulation only.",
        "The design document is '{plan}' and the destination is '{out}'. I'm authorizing inspection of the change set, no application.",
        "Wait, don't generate the files yet. Show the effect of '{plan}' on '{out}' first, read-only.",
        "Which generated paths would be added or changed? Compare '{out}' against '{plan}' without altering the tree.",
        "In the review meeting we'll decide whether '{plan}' can be applied. Produce the proposed change listing for '{out}', with zero writes.",
        "Before risking local edits, inspect the proposed operation for plan '{plan}' and folder '{out}'. No modifications.",
        "Plan '{plan}', destination '{out}', dry run only.",
        "I haven't authorized generation yet. I need the engine's preview for '{plan}' targeting '{out}'.",
        "We're evaluating '{plan}' for '{out}'. Show the action list before write authorization.",
    ),
    "write": (
        "We inspected the proposed file operations and signed off. Materialize the design in '{plan}' under '{out}' and let generation verify the scaffold.",
        "The worktree for the generated application is '{out}'. Use the approved '{plan}' now, creating or updating the actual project files.",
        "I need actual generated files for this milestone, and '{plan}' is the approved design. Apply it to '{out}'.",
        "Correction: I want the build written this time. Take '{plan}', generate into '{out}', and check what was generated.",
        "Generate our app from '{plan}' now. The whole destination path is '{out}', and writing there is approved.",
        "The architect's changes have been accepted. Bring '{out}' into line with '{plan}', including the scaffold checks.",
        "You have write authorization for this generated project. Run the normal application of '{plan}' with '{out}' as its destination.",
        "Approved, go ahead: apply '{plan}' into '{out}' on disk.",
        "We're done reviewing. Execute generation for '{out}' using '{plan}' and run the generation checks.",
        "I need to start implementing the generated project's assignments. Create the files in '{out}' using '{plan}' now.",
    ),
    "help": (
        "Before writing my first design, retrieve the compiler's example input document in TOML so I can edit a copy.",
        "A teammate hasn't seen the blueprint format. Print the built-in starter design rather than current project data.",
        "I want an example plan showing the table structure I should use. Get Flatcode's bundled input template.",
        "We need a concrete TOML starting point for discussing architecture with the team. Retrieve the sample blueprint.",
        "I'm not applying a design yet. I want the reference starter TOML that Flatcode prints for new projects.",
        "Could you get the example blueprint text? I'm drafting a new plan and will fill in the domain-specific values later.",
        "Need the compiler's editable example plan, in TOML.",
        "The file is still blank. Fetch the standard starter blueprint so I can work on the design.",
    ),
    "capabilities": (
        "I'm building a design editor's dropdowns. Retrieve the compiler's supported schema vocabulary as JSON.",
        "Before we draft new tables, fetch the machine-readable specification of the field types and blueprint operations that are accepted.",
        "I need the tool's JSON catalog of supported blueprint constructs. The current project's API names won't help.",
        "The plan editor needs to know the legal patterns for this compiler. Ask for its machine-readable capabilities.",
        "A colleague is editing the schema and needs to validate the vocabulary against the compiler. Get the list in JSON format.",
        "Retrieve the blueprint capabilities object so tooling can determine supported architectures, types and patterns.",
        "Need the compiler-supported blueprint vocabulary, raw JSON please.",
        "We already have a sample TOML plan. Now I need the structured capabilities data to populate editor suggestions.",
    ),
    "version": (
        "Two machines generated different results from the same plan. Find the installed Flatcode release before we compare their inputs.",
        "I want to record the generator version alongside our reproduction steps. Identify the local Flatcode version.",
        "The issue form asks for the Flatcode build we actually have in this environment. Retrieve that version.",
        "Before reporting a compatibility problem, check precisely which release of the engine is on the path.",
        "The scaffold may have been built by another release. Get the version of the executable we're invoking today.",
        "What's the installed engine version? Need it for a reproduction note.",
        "The build log is missing the Flatcode release. Get it directly from the local CLI.",
        "We're documenting our reproduction environment, starting with the version of Flatcode that's installed.",
    ),
    "test": (
        "The code is ready for behavioral verification. Run Cargo's full test suite and require its existing lockfile to remain authoritative.",
        "The formatting check passed. Run the Rust application tests next, with dependency versions fixed by Cargo.lock.",
        "I want execution evidence from the project's regular Rust tests. Fail if Cargo would need to update the lockfile.",
        "Before accepting the generated changes, execute the ordinary Cargo suite with the committed lockfile enforced.",
        "This is a trusted local crate. Run its tests using the exact locked dependencies, with no dependency resolution drift.",
        "Run the suite with Cargo now; insist that the dependency lock is up to date.",
        "Need the actual Rust test run with the lock fixed. No filtering.",
        "The code review is done; check behavior by running Cargo tests, using the manifest's existing lock.",
    ),
    "fmt": (
        "The CI formatting gate should detect differences without fixing them. Run Cargo's formatter check across every workspace package.",
        "Before reviewing the patch, check rustfmt compliance for all crates. Source modifications aren't approved.",
        "The behavioral tests passed already. Now check formatting across the whole project with Cargo, reporting differences only.",
        "I want the same non-writing formatter check for every member of this workspace that we'd run in CI.",
        "Inspect the formatting of all packages with cargo fmt in check mode. Don't rewrite files.",
        "Run the workspace-wide Rust formatting audit; the existing formatting must be evaluated as submitted.",
        "Need rustfmt's report for every crate, check-only.",
        "The diff is under review. Have Cargo check all Rust formatting while leaving the submitted source untouched.",
    ),
    "clippy": (
        "Run the lint gate against every Rust target, including tests, using the existing Cargo lockfile. Any warning must fail the check.",
        "The tests are green. Execute Clippy over all targets, enforce the lockfile, and make warning-level findings errors.",
        "I need strict static lint results from Cargo for all targets. Keep dependency resolution locked and reject every warning.",
        "For lint verification, let Clippy inspect the complete set of targets with locked dependencies. Set warnings to deny.",
        "Before acceptance, exercise Clippy's full target coverage; Cargo must honor the current lockfile, and warnings are failures.",
        "Run Cargo Clippy across all targets with dependencies locked and zero tolerated warnings.",
        "Need the strict lint gate: Clippy, all targets, locked, deny warnings.",
        "We already ran functional and formatting checks. Now invoke Clippy for every target without lockfile updates and with warnings treated as errors.",
    ),
    "print": (
        "I'm deciding if '{query}' fits the project. Show the standalone Rust export in the terminal before we select any destination.",
        "Bring '{query}' and its dependencies into the review as text. Creating a source file hasn't been approved yet.",
        "I want to inspect what the engine returns for the feature phrase '{query}'. Send the Rust source to standard output only.",
        "I haven't chosen a module path yet. Display the Rust implementation for '{query}' without persisting it.",
        "No file needed at this point. Retrieve the standalone Rust for '{query}' and print it.",
        "Before importing an implementation, I'd like to examine the code returned for '{query}'. Don't write it anywhere.",
        "Need to read the export for '{query}', terminal output only.",
        "The architect wants to see a candidate implementation of '{query}' in a review. Display the source and leave the filesystem alone.",
    ),
    "export": (
        "We need a single reusable Rust file for '{query}'. Create it at '{out}', including the required helpers.",
        "The code for '{query}' was reviewed and accepted. Write the standalone export to the new path '{out}'.",
        "I chose '{out}' for a new source file. Have the engine export the feature described by '{query}' directly there.",
        "We're importing one feature into the codebase, not constructing an application. Save '{query}' as '{out}'.",
        "I want this export on disk, ready for integrating later. Write the complete Rust source for '{query}' into the fresh file '{out}'.",
        "Put the self-contained Rust export requested as '{query}' at '{out}'; I've approved this file creation.",
        "Need '{query}' saved to '{out}' as a single new Rust file.",
        "The target file does not exist yet. Export the requested feature '{query}' into '{out}' rather than printing it.",
    ),
    "retry": (
        "That export can't replace '{old}' because it contains edits. Create the standalone '{query}' source in the alternate file '{out}'.",
        "The original output location '{old}' was occupied. Retry the same feature phrase '{query}' with '{out}' as the new file path.",
        "Please keep the file at '{old}'. The engine should instead write its export for '{query}' to the free path '{out}'.",
        "I found a safe destination for the rejected export: '{out}'. Export '{query}' there, leaving '{old}' alone.",
        "The existing-file protection was correct. Keep '{old}' and run the export of '{query}' with the full new destination '{out}'.",
        "Correction to the previous export: use '{out}' for '{query}'. '{old}' is important and must survive.",
        "Retry '{query}' into '{out}'; the earlier '{old}' location is already taken.",
        "I need the new copy of '{query}' kept separately from the implementation in '{old}'. Write the export at '{out}' exactly as named.",
        "Only the destination changed after the collision. Generate '{query}' in '{out}', with '{old}' preserved.",
    ),
}


@dataclass(frozen=True)
class Replay:
    command: str
    kind: str
    fields: dict[str, str]
    selector: str

    @property
    def plan(self) -> str:
        return self.fields.get("plan", "")

    @property
    def qualified(self) -> bool:
        return "." in self.selector

    @property
    def canonical(self) -> str:
        if self.qualified or not self.selector:
            return self.selector
        namespace = "module" if self.kind == "main" else self.kind
        return f"{namespace}.{self.selector}"


def _replayed(command: str, kinds: dict[str, str]) -> Replay:
    args = shlex.split(command)
    kind, fields = request_fields(args, kinds)
    selector = args[2] if "name" in fields else ""
    return Replay(command, kind, fields, selector)


def _question_kind(replay: Replay) -> str:
    if replay.kind == "service":
        name = replay.fields["name"]
        if name.startswith(("latest_", "current_")):
            return "latest"
        if name.startswith("by_") and name.endswith("_id"):
            return "lookup"
        if name.startswith("find_"):
            return "search"
    return replay.kind


def _context(project: str, replay: Replay, rng: random.Random, *, bare: bool, qualified: bool) -> str:
    if replay.kind in ("test", "fmt", "clippy"):
        return rng.choice(
            (
                f"In the trusted {project} Rust project root.",
                f"Working directory: trusted {project} application.",
            )
        )
    if replay.kind in ("preview", "write") or not replay.plan:
        return f"Working on {project}."
    plan = replay.plan
    if plan == "blueprint.toml":
        context = rng.choice(
            (f"{project}, default blueprint.toml.", f"For {project}, use the default plan (blueprint.toml).")
        )
    else:
        context = rng.choice((f"{project}: design file '{plan}'.", f"Use '{plan}' for {project}."))
    if bare:
        return context + " Use the short, unqualified lookup name."
    if qualified:
        return context + " Keep the fully qualified selector."
    return context


def _mixed_menu(target: Replay, selectors: list[str], rng: random.Random) -> list[str]:
    # Keep colliding names together, even when only part of the index is shown.
    name = target.fields["name"]
    same_name = [key for key in selectors if key.partition(".")[2] == name]
    other = [key for key in selectors if key not in same_name]
    menu = same_name + rng.sample(other, min(len(other), 5))
    rng.shuffle(menu)
    return menu


# Paired choices target the exact role of a shared name, including cross-command confusions.
COLLISION_QUESTIONS = {
    "policy": (
        "I need to see the business condition I must supply for {name}. Find the brief governing inclusion of records.",
        "The previous lookup gave me executable API details. I'm responsible for deciding which incoming records qualify for {name}. Fetch that assignment instead.",
        "The reviewer flagged the inclusion predicate of {name}. Select the editable rule, including its file and expected inputs.",
    ),
    "module": (
        "I own the totals and empty-case behavior for {name}. Choose the contract that describes that hand-written calculation.",
        "The last lookup showed a filtering predicate. This time I need the report implementation requirements for {name}.",
        "I need the acceptance obligations for the business report named {name}. Pick its assignment from the mixed index.",
    ),
    "service": (
        "For {name} I already have the input slice and only need the callable that performs this one stage. Select the direct generated API.",
        "I mistakenly opened the editable eligibility rule. I actually need the generated {name} service that calls the rule.",
        "The pipeline is wired. Now I want the signature of the {name} operation that I can invoke on loaded records by itself.",
    ),
    "workflow": (
        "The single-step call expects records, but I am supplying a source and need the whole result view for {name}. Which generated binding should I inspect?",
        "I opened the generated service by mistake. Find the orchestrator named {name}, with the input adapter and result view.",
        "My responsibility is to call the complete {name} sequence. Select the generated pipeline entry point from these names.",
    ),
}


def scenarios(project: str, examples: list[tuple[str, str]], kinds: dict[str, str]) -> list[tuple[str, str]]:
    """Add diverse requests without synthesizing any new command or argument vector."""
    replays = [_replayed(command, kinds) for command in dict.fromkeys(command for _, command in examples)]
    selectors: dict[str, set[str]] = defaultdict(set)
    aliases: dict[tuple[str, str], set[str]] = defaultdict(set)
    for replay in replays:
        if replay.selector:
            selectors[replay.plan].add(replay.canonical)
            aliases[(replay.plan, replay.canonical)].add(replay.selector)
    plans = sorted({replay.plan for replay in replays if replay.plan})
    rng = random.Random(f"scenarios:{project}")
    seen = {prompt for prompt, _ in examples}
    rows: list[tuple[str, str]] = []

    for replay in replays:
        kind = _question_kind(replay)
        menu = sorted(selectors[replay.plan])
        alias_pair = len(aliases[(replay.plan, replay.canonical)]) > 1
        context = _context(
            project,
            replay,
            rng,
            bare=alias_pair and not replay.qualified,
            qualified=alias_pair and replay.qualified,
        )

        def add(prompt: str) -> None:
            if prompt in seen:
                raise ValueError(f"repeated scenario for {project}: {prompt}")
            seen.add(prompt)
            rows.append((prompt, replay.command))

        choices = QUESTIONS[kind]
        # Keep most examples focused on a single operation, with no synthetic tool output.
        for index, template in enumerate(rng.sample(choices, 5)):
            question = template.format(**replay.fields)
            if index == 0:
                add(f"One shell command, please. {context} {question}")
            elif index == 1:
                add(f"{context}\n{question}")
            elif index == 2:
                add(f"{question}\n{context}")
            else:
                add(f"{context} {question}")

        if replay.qualified:
            mixed = _mixed_menu(replay, menu, rng)
            peers = [key for key in menu if key.partition(".")[2] == replay.fields["name"]]
            if len(peers) > 1 and kind in COLLISION_QUESTIONS:
                for template in COLLISION_QUESTIONS[kind]:
                    rng.shuffle(mixed)
                    labels = " | ".join(mixed)
                    add(f"{context}\nIndex excerpt: {labels}\n{template.format(**replay.fields)}")
            else:
                template = rng.choice(choices)
                add(
                    f"{context}\nNotes from the design index: {', '.join(mixed)}.\nUse its matching qualified key. {template.format(**replay.fields)}"
                )

        if replay.plan and len(plans) == 2:
            alternate = next(plan for plan in plans if plan != replay.plan)
            if kind in ("preview", "write"):
                plan, out = replay.plan, replay.fields["out"]
                if plan == "blueprint.toml":
                    request = f"We haven't switched to '{alternate}' yet. The initial design is '{plan}', for destination '{out}'."
                    operation = (
                        "Simulate its generation without writing."
                        if kind == "preview"
                        else "Generate the initial files on disk now."
                    )
                    add(f"{request} {operation}")
                else:
                    request = f"'{out}' was scaffolded from '{alternate}' and contains local edits. The replacement design is '{plan}'."
                    operation = (
                        "Show the proposed regeneration without changing files."
                        if kind == "preview"
                        else "The review has approved it. Apply the replacement and run the scaffold checks."
                    )
                    add(f"{request} {operation}")
                    if kind == "preview":
                        add(
                            f"We've already updated '{out}' using '{plan}'. Compare it against the same plan again to verify whether changes remain; no new writes."
                        )
            else:
                question = rng.choice(choices).format(**replay.fields)
                add(f"Both '{alternate}' and '{replay.plan}' are present. {context} {question}")
                if kind in ("tasks", "bindings") and replay.plan != "blueprint.toml":
                    old = next(
                        (
                            key.partition(".")[2]
                            for key in sorted(selectors[alternate])
                            if key.startswith("policy.")
                        ),
                        None,
                    )
                    if old:
                        request = (
                            "Inventory the new editable assignments so I can find the replacement."
                            if kind == "tasks"
                            else "Get the current set of generated symbols so I can find its replacement."
                        )
                        add(f"Looking up {old} in '{replay.plan}' failed after the plan change. {request}")

    return rows

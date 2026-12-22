# Markdown style guide

> The house style for Flatcode's developer documentation: short, scannable pages that stay tied to the code.

This guide covers READMEs anywhere in the repository and guides under `docs/`. Apply it to new documents and to any existing document you materially change. [AGENTS.md](../AGENTS.md) is repository law and keeps its legal shape; imported reference documents such as the [Rust idioms and patterns review guide](rust-idioms-and-patterns-review.md) may keep their original layout and copyright header. Where this guide and a law disagree, the law wins.

## At a glance

| The reader needs to… | Use |
| --- | --- |
| know what the page is for | a `#` title, a one-line `>` summary, and a short introduction |
| compare parallel facts | a table, opening with an **At a glance** table when several things are compared |
| complete ordered work | a numbered list with one action per step |
| follow a flow, lifecycle or dependency | a Mermaid diagram that earns its place |
| notice a limit before acting | one GitHub callout beside the action |
| run or copy code | a fenced block with its language |
| read the detail elsewhere | a relative link to the heading that owns it |

## Page shape

Every README or guide starts with:

1. A `#` title. One per page.
2. A one-line `>` summary of why the page exists.
3. A short introduction: what it covers, who it is for, and the boundary it owns.

The root README is the one exception: it may open with a banner image before the title and place one row of workflow status badges after the summary. No other page carries a banner or badge.

Then use the sections that fit the content. An area README usually has "What it owns" and "What it does not own"; a guide usually has its rules or steps and a checklist.

- Use `##` for sections and `###` for detail. Do not skip heading levels or use bold paragraphs as headings.
- Use sentence case and no trailing punctuation in headings. Prefer specific headings; for procedures, name the task.
- Put a blank line before and after every heading, table, list and code block.
- Name files in lowercase kebab-case, and use `README.md` for the page that describes a directory.

## Write for the reader

- Write in the present tense and active voice. Say what the thing does, not what it is intended to do.
- Describe only what is true now. Label planned, pending, unsupported and deferred behaviour as such; never present it as working.
- Use the exact names and identifiers from the repository law. Put code, paths, flags, status strings, law IDs and check IDs in `inline code`.
- Explain each thing once. Link to the heading that owns it instead of repeating it.
- Address the reader directly when giving instructions. Keep the tone plain: avoid marketing adjectives, "simply", "just", "obviously", and jokes.
- Do not use emojis. The root README may carry one banner image and one status badge per workflow defined in `.github/workflows/`, in one row after the summary. Do not add third-party, per-job or vanity badges, including download, version, coverage, license and star badges. Workflow status badges are the only hotlinked images; commit the banner and any other images to the repository instead of hotlinking them, and give every image descriptive alt text.
- Verify a fact against the code or the canonical document before restating it. A restyle must not change a fact; a changed fact gets its own review.

## Tables

Use a table when the reader compares several options, fields, guarantees or outcomes.

- Open with an **At a glance** table when the reader must choose among several parallel things. The first column names the choice; later columns give what the reader needs to decide.
- Name columns for the decision or fact they hold. Keep each cell to a phrase or a short sentence; put extended explanation below the table.
- Use the same columns in every row. Do not put ordered procedures or paragraphs of prose into a table.
- Link to the section that owns more detail instead of writing it in a cell.

## Lists and steps

- Use a numbered list when the order matters; use bullets when it does not.
- Write one action per step. Put any prerequisite before the step that needs it, and put the effect beside the action.
- Keep one grammatical form within a list: sentences end with a full stop; noun phrases do not.
- Keep nesting shallow. If a list needs more than two levels, promote part of it to a heading or table.
- Do not use a numbered list for parallel facts; use a table or bullets.

## Code and commands

- Fence every code or output block and give it a language: `rust`, `toml`, `json`, `sh`, `text`, `mermaid`, or `markdown`.
- Use `sh` for shell commands. Make them copyable: omit the `$` prompt, and show any prerequisite directory or environment variable first. Show output separately in a `text` block.
- Put file names, paths, commands, flags, environment variables, symbols, statuses and IDs in `inline code`. When the reader may need to open the file, make it a link instead: [the domain README](../src/domain/README.md).
- Examples must be valid and current. Label a fragment as illustrative when it is not runnable.
- Never include secrets, credentials or real account data in an example.

## Callouts

Use a GitHub alert for a caveat the reader could get wrong: a cost, a safety limit, data loss, an unproven guarantee, or a condition that changes the outcome.

| Alert | Use for |
| --- | --- |
| `[!NOTE]` | context that helps the reader understand, not a warning |
| `[!IMPORTANT]` | a condition, requirement or fact the reader must not miss |
| `[!WARNING]` | risk of incorrect results, data loss or dangerous behaviour |
| `[!CAUTION]` | an irreversible action or a hard limit |

Place the callout beside the step or claim it affects, before the reader acts. Combine related caveats into one alert, and never place two alerts next to each other. Ordinary emphasis belongs in prose, not in an alert.

```markdown
> [!IMPORTANT]
> A timeout is not a pass.
```

## Diagrams

Use a Mermaid diagram when a flow, lifecycle, state machine or dependency is easier to see than to read. Do not add a diagram for decoration.

- Use `flowchart` for flows and dependency diagrams, `stateDiagram-v2` for states and `sequenceDiagram` for ordered exchanges.
- Give nodes short labels; quote a label that contains spaces or punctuation, as in `Plan["Plan the change"]`.
- Show the direction that matches the explanation. Keep branches and labels deliberate; do not include every implementation detail.
- Every diagram must parse and agree with the text. The text must still be complete without the diagram.
- Do not use Mermaid for commands, file lists, tables, or content the reader must copy.

For example, an approval flow:

```mermaid
flowchart LR
    Draft["Draft"] --> Review["Review"]
    Review -->|Changes requested| Draft
    Review -->|Approved| Merge["Merge"]
```

## Links and anchors

- Use relative links for repository files and heading anchors, for example [the product goals](../README.md#what-we-are-trying-to-achieve). Use external links for sources; never leave a bare URL in the body text.
- Link text names the destination: [the validation model](design/verification.md#evidence-and-obligations), not "here".
- Keep a heading's anchor stable when other pages link to it. When a heading moves or is renamed, update every inbound link in the same change.
- Explain shared content in one place and link to it; do not maintain two versions of the same rule or fact.
- Check that every link and anchor resolves before you finish.

## READMEs and guides

A module or layer README is a map of one boundary. It says, in this order and dropping what does not apply:

1. What the area is for.
2. What it owns.
3. What it does not own and where that lives.
4. The main types, commands or relationships a reader needs.
5. Related documents.

A guide is a repeatable method rather than a map. It states who it is for and its scope, gives the method, and ends with a checklist or a way to tell the work is done. A guide that would outgrow a section gets its own page.

A page that describes code is updated in the same change as the code it describes. When content is shared, link to its heading; do not copy the section.

## Checking documentation

The repository uses `markdownlint-cli2` with [its configuration](../.markdownlint-cli2.jsonc). Run the pinned version before submitting a documentation change:

```sh
npx markdownlint-cli2@0.23.3
```

The configuration keeps the default rules. Line length (MD013) is off because tables and links run long; a first-line heading (MD041) is not required because imported reference documents may carry a copyright header before their H1 and the root README may open with a banner. Do not disable another rule to make a page pass; fix the page instead.

Previews need a renderer that understands GitHub callouts and Mermaid, such as GitHub or a Markdown viewer extension. Check the rendered page for broken tables, alerts, diagrams and anchors before finishing.

A documentation change is ready when lint passes, links and anchors resolve, diagrams render, and the review checklist below is satisfied.

## Review checklist

- [ ] The page has one `#` title, a one-line `>` summary and a short introduction.
- [ ] It describes current behaviour; planned or deferred work is labelled.
- [ ] Headings use sentence case and no level is skipped.
- [ ] Parallel facts are in a table; ordered work is in a numbered list with one action per step.
- [ ] Commands are fenced with their language and are copyable.
- [ ] Caveats are in a single callout beside the action, with no adjacent alerts.
- [ ] A Mermaid diagram is used only where it clarifies, and it renders.
- [ ] Links and anchors resolve; shared content is not copied.
- [ ] There are no emojis. Any banner and badges are on the root README only; badges are workflow status badges linked to their workflow, and every image has descriptive alt text.
- [ ] Facts were checked against the code or canonical document.
- [ ] `npx markdownlint-cli2@0.23.3` passes.

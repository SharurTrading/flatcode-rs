![Flatcode](.github/assets/flatcode-banner.svg)

# Flatcode

**Flatcode turns a short design into a Rust project that AI agents can build and a person can read.**

1. **An architect designs.** Claude Opus, GPT or a person writes a blueprint with the data, commands, rules, file layout and tests.
2. **Flatcode generates.** You get an ordinary Rust project with parsing, storage, rollback and tests in place. It has no Flatcode dependency.
3. **A coder fills in the rules.** Flatcode hands out one function at a time, so a free local model can do it.
4. **Flatcode checks.** `flatcode verify` runs the architect’s tests and refuses code that can crash, hang or hide a failure.

[Proof of concept](docs/proof-of-concept.md) · [Example blueprint](examples/toolshed/blueprint.toml) · Rust [catalog](catalog/rust/README.md)

## What we are trying to achieve

Code you can read, trust and maintain, even when a small model wrote it. That matters more to us than speed or token use.

## Quick start

1. Install Rust 1.100.1, then run this in the checkout.

   ```sh
   cargo install --path . --locked --bin flatcode
   ```

2. Open Claude Code or Codex in the checkout and describe the app you want.

   > Follow `.agents/skills/flatcode-architect/SKILL.md` and build an equipment hire shop in ~/hire. Ask me about any unclear rule. Work one section at a time and review each one.

3. Read the finished rules, and ask for changes the same way.

That is all a person needs. The agent reads its own guide.

## Use a free local coder

Add this tool once, then say “give the coding to Muse” in your request. The architect still designs, tests and reviews.

```sh
claude mcp add --scope user muse -- python3 "$PWD/tools/muse_coder.py"
codex mcp add muse -- python3 "$PWD/tools/muse_coder.py"
```

- It needs these [model files](docs/design/evaluation.md#local-settings-for-handler-work) and about 21 GB of memory. Avoid heavy work beside it.
- In Codex, also set `tool_timeout_sec = 1800` under `[mcp_servers.muse]`.
- Muse runs only when you ask and unloads after 15 idle minutes.
- Each assignment, including your code, is logged on your computer in `~/.local/share/muse-coder/assignments.jsonl`.

## What the architect writes

This is part of the [tool shed example](examples/toolshed/blueprint.toml).

```toml
[commands]
lend = ["member", "tool"]

[sections]
shed.loans = ["lend", "take_back"]  # src/shed/loans.rs

[rules]
lend = "Move the deposit from balance to held and record the borrower. Refuse member 0, a tool already out or a balance below the deposit."
```

| Command | What it does |
| --- | --- |
| `flatcode apply blueprint.toml --out app` | Generate or update the project and keep finished code |
| `flatcode task lend` | Show one assignment |
| `flatcode verify blueprint.toml --out app` | Check the finished app |
| `flatcode get "fast search"` | Print a tested component from the Rust [catalog](catalog/rust/README.md) |

## Guides

[Architect](.agents/skills/flatcode-architect/SKILL.md) · [Coder](.agents/skills/flatcode-coder/SKILL.md) · [Component author](.agents/skills/flatcode-author/SKILL.md) · [Changing Flatcode](AGENTS.md)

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

**It does not save money yet.** In our [first cost trial](docs/proof-of-concept.md#does-it-save-money), a strong model alone matched Flatcode’s quality for less. Its use today is getting dependable code from a free local model, with a strong model in charge.

## Quick start

1. Install Rust 1.101.0, then run this in the checkout.

   ```sh
   cargo install --path . --locked --bin flatcode
   ```

2. Open Claude Code or Codex in the checkout and describe the app you want.

   > Follow `.agents/skills/flatcode-architect/SKILL.md` and build an equipment hire shop in ~/hire. Ask me about any unclear rule. Work one section at a time and review each one.

3. Read the finished rules, and ask for changes the same way.

That is all a person needs. The agent reads its own guide.

## Use a free local coder

We use **Muse Glimmer 1.5 30B**, a 4-bit GGUF from Unsloth, with a small helper model that guesses ahead. It writes about 40 tokens a second on an M2 Max with 32 GB. The architect still designs, tests and reviews.

1. Install [Unsloth](https://unsloth.ai), which provides `llama-server` in `~/.unsloth/llama.cpp`. We use build 13656. To use another copy, set `MUSE_LLAMA_SERVER` to its path.

2. Download both files, 17.6 GB in total, to the default Hugging Face cache.

   ```sh
   hf download unsloth/Muse-Glimmer-1.5-30B-GGUF \
     Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf \
     dflash-Muse-Glimmer-1.5-30B-Q4_K_M.gguf \
     --revision 3fd47b689ebdc2e160b537717cae869a85e1811a
   ```

3. Add the tool to Claude Code, Codex or both.

   ```sh
   claude mcp add --scope user muse -- python3 "$PWD/tools/muse_coder.py"
   codex mcp add muse -- python3 "$PWD/tools/muse_coder.py"
   ```

   Codex stops a tool after one minute by default. In `~/.codex/config.toml`, add `tool_timeout_sec` to the section that command created.

   ```toml
   [mcp_servers.muse]
   tool_timeout_sec = 1800
   ```

4. Start a new session and say “give the coding to Muse” in your request.

The tool starts the model with these settings, so Unsloth can stay closed.

```sh
llama-server -m Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf \
  -md dflash-Muse-Glimmer-1.5-30B-Q4_K_M.gguf \
  --spec-type draft-dflash2 --spec-draft-n-max 7 \
  -fa on -b 2048 -ub 2048 -ctk q8_0 -ctv q8_0 \
  -c 307200 -np 2 -no-kvu --cache-ram 2048 \
  --host 127.0.0.1 --port 58493 --sleep-idle-seconds 900
```

| Setting | Value |
| --- | --- |
| Coders | 2 at once, or up to 4 if the architect finds enough free memory |
| Context | 150k for each coder, stored in 8-bit |
| Context reset | Kept for assignments on the same feature, cleared when the feature changes |
| Each request | Temperature 0, low reasoning effort, up to 12,000 tokens in a reply |
| Memory | About 20 GB with 2 coders and 23 GB with 4 |
| Idle | Unloads after 15 minutes |
| Log | Every assignment, including your code, in `~/.local/share/muse-coder/assignments.jsonl` on your computer |

[How we chose these settings](docs/design/evaluation.md#local-settings-for-handler-work). Change them in [`tools/muse_coder.py`](tools/muse_coder.py).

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

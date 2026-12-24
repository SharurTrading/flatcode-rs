#!/usr/bin/env python3
"""MCP server that lets an architect hand coding assignments to a local Muse.

Muse starts on the first assignment and unloads after 15 idle minutes. Every
client shares one model server, so Claude Code and Codex can both be connected.
Each assignment is logged on this computer so repeated mistakes can be found.
"""

import concurrent.futures
import difflib
import fcntl
import json
import os
import re
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

PORT = int(os.environ.get("MUSE_PORT", "58493"))
STATE = Path(os.environ.get("MUSE_STATE", Path.home() / ".cache/muse-coder"))
LOG = Path(os.environ.get("MUSE_LOG", Path.home() / ".local/share/muse-coder/assignments.jsonl"))
LLAMA_SERVER = os.environ.get("MUSE_LLAMA_SERVER", str(Path.home() / ".unsloth/llama.cpp/llama-server"))
MODELS = Path.home() / ".cache/huggingface/hub/models--unsloth--Muse-Glimmer-1.5-30B-GGUF/snapshots"
MOST_CODERS = 4
USUAL_CODERS = 2
CODER_CONTEXT = 153600
IDLE_SECONDS = 900
START_SECONDS = 180
CALL_SECONDS = 1500
MAX_REPLY_TOKENS = 12000
MAX_DIFF_LINES = 400
RULES = """You are a coder working for an architect. Do only the assignment.
Write clear, simple code that a person can review. Do not change behaviour you were not asked to change.
Call the functions you are shown instead of rewriting them.
Outside tests, never use unwrap, expect, panic, unreachable, exit, abort or a loop that cannot end. Return an error or a refusal.
Never invent a value to fill a case that cannot happen. Arrange the code so it needs no branch.
If such a case can still occur, return an error the caller can tell from a normal refusal. A bare return, continue, None, Ok(()) or log line hides it.
Never add an allow attribute or swap in a similar call to get past a lint. If the design forces one of these, say so after the files.
For every file you are asked to write, reply with its complete new contents in exactly this form:
<<<FILE path
contents
>>>FILE
Put any question or concern in one or two sentences after the files."""

FILE_BLOCK = re.compile(r"^<<<FILE (.+?)\n(.*?)^>>>FILE", re.S | re.M)

conversations = {}
written = {}


class AssignmentError(Exception):
    """A problem the architect can act on."""


def healthy():
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/health", timeout=5) as reply:
            return reply.status == 200
    except (urllib.error.URLError, OSError):
        return False


def settings(coders):
    """Server options that give each coder its own context."""
    return (
        "--spec-type draft-dflash2 --spec-draft-n-max 7 -fa on -b 2048 -ub 2048 -ctk q8_0 -ctv q8_0 "
        f"-c {coders * CODER_CONTEXT} -np {coders} -no-kvu --cache-ram 2048 "
        f"--host 127.0.0.1 --sleep-idle-seconds {IDLE_SECONDS}"
    ).split()


def model_files():
    for folder in sorted(MODELS.glob("*")):
        model = folder / "Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf"
        helper = folder / "dflash-Muse-Glimmer-1.5-30B-Q4_K_M.gguf"
        if model.exists() and helper.exists():
            return model, helper
    raise AssignmentError(f"The Muse model files are missing from {MODELS}")


def ensure_running(coders):
    """Start Muse once, even when several clients ask at the same moment.

    A running server keeps its size, and extra requests wait their turn.
    """
    STATE.mkdir(parents=True, exist_ok=True)
    with open(STATE / "lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if healthy():
            return
        model, helper = model_files()
        with open(STATE / "server.log", "w") as log:
            server = subprocess.Popen(
                [LLAMA_SERVER, "-m", str(model), "-md", str(helper), "--port", str(PORT), *settings(coders)],
                stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True,
            )
        (STATE / "pid").write_text(str(server.pid))
        deadline = time.monotonic() + START_SECONDS
        while not healthy():
            if server.poll() is not None or time.monotonic() > deadline:
                server.kill()
                tail = (STATE / "server.log").read_text(errors="replace")[-600:]
                raise AssignmentError(f"Muse did not start:\n{tail}")
            time.sleep(0.5)


def stop():
    """Stop only the server this tool started."""
    pid_file = STATE / "pid"
    if not pid_file.exists():
        return "Muse was not started by this tool."
    pid = int(pid_file.read_text())
    command = subprocess.run(["ps", "-o", "command=", "-p", str(pid)], capture_output=True, text=True).stdout
    pid_file.unlink()
    if "llama-server" not in command or str(PORT) not in command:
        return "Muse is not running."
    os.kill(pid, signal.SIGTERM)
    return "Muse stopped."


def inside(project, name):
    path = (project / name).resolve()
    if not path.is_relative_to(project) or ".git" in path.relative_to(project).parts:
        raise AssignmentError(f"{name} is outside the project")
    return path


def diff(name, before, after):
    return list(difflib.unified_diff(before.splitlines(), after.splitlines(), name, name, lineterm=""))


def architect_changes(project, names):
    """Show edits made since a coder last wrote these files."""
    changes = []
    for name in names:
        path = inside(project, name)
        if path in written:
            changes += diff(name, written[path], path.read_text() if path.exists() else "")
    return "\n".join(changes)


def log(entry):
    """Append one assignment and return a note if that failed."""
    try:
        LOG.parent.mkdir(parents=True, exist_ok=True)
        with os.fdopen(os.open(LOG, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600), "a") as file:
            fcntl.flock(file, fcntl.LOCK_EX)
            file.write(json.dumps(entry) + "\n")
        return ""
    except OSError as error:
        return f"\n(not logged: {error})"


def ask(messages, usage):
    body = json.dumps({"messages": messages, "temperature": 0, "max_tokens": MAX_REPLY_TOKENS,
                       "reasoning_effort": "low"}).encode()
    request = urllib.request.Request(f"http://127.0.0.1:{PORT}/v1/chat/completions", body,
                                     {"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=CALL_SECONDS) as reply:
            answer = json.load(reply)
    except urllib.error.HTTPError as error:
        raise AssignmentError(f"Muse refused the request: {error.read().decode(errors='replace')[:400]}") from error
    except OSError as error:
        raise AssignmentError(f"Muse stopped responding: {error}") from error
    counts = answer.get("usage", {})
    usage.update(prompt_tokens=counts.get("prompt_tokens"), reply_tokens=counts.get("completion_tokens"))
    choice = answer["choices"][0]
    if choice["finish_reason"] == "length":
        raise AssignmentError("Muse ran out of reply space. Give it a smaller assignment.")
    return choice["message"]["content"]


def prompt(project, assignment, first):
    parts = [RULES] if first else []
    for name in assignment.get("read", []):
        parts.append(f"File {name}:\n{inside(project, name).read_text()}")
    for name in assignment.get("write", []):
        path = inside(project, name)
        parts.append(f"File to write, {name}, currently:\n{path.read_text()}" if path.exists()
                     else f"File to write, {name}, does not exist yet.")
    return "\n\n".join([*parts, f"Assignment:\n{assignment['task']}"])


def save(project, allowed, reply):
    """Write only the files the architect named and return what changed."""
    blocks = dict(FILE_BLOCK.findall(reply))
    unexpected, missing = sorted(set(blocks) - set(allowed)), sorted(set(allowed) - set(blocks))
    if unexpected or missing:
        raise AssignmentError(f"Nothing was written. Missing files: {missing}. Files not assigned: {unexpected}.\n{reply}")
    changes = []
    for name, contents in blocks.items():
        path = inside(project, name)
        before = path.read_text() if path.exists() else ""
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
        written[path] = contents
        changes += diff(name, before, contents)
    if len(changes) > MAX_DIFF_LINES:
        changes = [*changes[:MAX_DIFF_LINES], f"... {len(changes) - MAX_DIFF_LINES} more changed lines; read the files."]
    return "\n".join([*changes, FILE_BLOCK.sub("", reply).strip()]).strip()


def run_one(project, assignment):
    coder, allowed = assignment["coder"], assignment.get("write", [])
    key = (str(project), coder)
    feature = assignment["feature"]
    last_feature, history = conversations.get(key, (feature, []))
    if last_feature != feature:
        history = []
    entry = {"at": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "project": str(project), "coder": coder,
             "feature": feature, "turn": len(history) // 2 + 1, "task": assignment["task"],
             "read": assignment.get("read", []), "write": allowed}
    started = time.monotonic()
    try:
        entry["architect_changes"] = architect_changes(project, allowed)
        messages = [*history, {"role": "user", "content": prompt(project, assignment, not history)}]
        reply = ask(messages, entry)
        conversations[key] = (feature, [*messages, {"role": "assistant", "content": reply}])
        ok, result = True, save(project, allowed, reply) if allowed else reply
    except (AssignmentError, OSError, UnicodeDecodeError) as error:
        ok, result = False, str(error)
    seconds = round(time.monotonic() - started)
    note = log({**entry, "seconds": seconds, "ok": ok, "result": result})
    return ok, f"## {coder} {f'finished in {seconds}s' if ok else 'failed'}\n{result}{note}"


def assign(arguments):
    project = Path(arguments["project"]).resolve()
    assignments = arguments["assignments"]
    at_once = arguments.get("at_once", USUAL_CODERS)
    if not 1 <= at_once <= MOST_CODERS:
        raise AssignmentError(f"at_once must be 1 to {MOST_CODERS}.")
    if not project.is_dir():
        raise AssignmentError(f"{project} is not a folder")
    coders = [item["coder"] for item in assignments]
    writes = [inside(project, name) for item in assignments for name in item.get("write", [])]
    if len(set(coders)) != len(coders):
        raise AssignmentError("Each assignment needs a different coder.")
    if len(set(writes)) != len(writes):
        raise AssignmentError("Two coders cannot write the same file.")
    ensure_running(at_once)
    with concurrent.futures.ThreadPoolExecutor(at_once) as lanes:
        results = list(lanes.map(lambda item: run_one(project, item), assignments))
    return "\n\n".join(text for _, text in results), any(ok for ok, _ in results)


TEXT = {"type": "string"}
PATHS = {"type": "array", "items": TEXT}
TOOLS = [
    {
        "name": "assign",
        "description": (
            "Use only when the user asks for Muse, a local model or local coders. Never choose it yourself. "
            "Hands coding work to Muse, a free coding model on this computer. You are the architect: decide the "
            "design, give each coder one small, complete assignment with its rules and limits, then review the diff "
            "and run the tests yourself. Two assignments in a call run at once unless you set at_once. Have one coder write a section's "
            "code and another write its tests from your rules, not from the code. Each coder has its own context. It "
            "remembers its earlier assignments for the same feature and starts empty on a new one. Muse sees only "
            "the files you list."
        ),
        "inputSchema": {
            "type": "object",
            "required": ["project", "assignments"],
            "properties": {
                "project": {**TEXT, "description": "Absolute path of the project folder"},
                "at_once": {
                    "type": "integer", "minimum": 1, "maximum": MOST_CODERS, "default": USUAL_CODERS,
                    "description": "Coders working at once. Muse needs about 20 GB for two and 1.3 GB for each one "
                                   "more. Before going above two, check that enough memory is free and that no build "
                                   "or test suite will run. To add coders to a running Muse, call stop first",
                },
                "assignments": {
                    "type": "array", "minItems": 1, "maxItems": MOST_CODERS,
                    "items": {
                        "type": "object",
                        "required": ["coder", "feature", "task"],
                        "properties": {
                            "coder": {**TEXT, "description": "Name of the coder, such as stays-code or stays-tests"},
                            "feature": {**TEXT, "description": "Feature or section this belongs to. A new name clears this coder's context"},
                            "task": {**TEXT, "description": "What to do, with the business rules and exact limits"},
                            "read": {**PATHS, "description": "Files to show the coder, relative to the project"},
                            "write": {**PATHS, "description": "Files the coder replaces. Leave out to get a text reply"},
                        },
                    },
                },
            },
        },
    },
    {
        "name": "stop",
        "description": "Unload Muse now to free memory. It also unloads after 15 idle minutes.",
        "inputSchema": {"type": "object", "properties": {}},
    },
]


def call(params):
    try:
        if params["name"] == "assign":
            text, ok = assign(params["arguments"])
        elif params["name"] == "stop":
            text, ok = stop(), True
        else:
            raise AssignmentError(f"Unknown tool {params['name']}")
    except (AssignmentError, KeyError) as error:
        text, ok = str(error), False
    return {"content": [{"type": "text", "text": text}], "isError": not ok}


def respond(request):
    method, params = request.get("method"), request.get("params") or {}
    if method == "initialize":
        return {"protocolVersion": params.get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}},
                "serverInfo": {"name": "muse-coder", "version": "1"}}
    if method == "tools/list":
        return {"tools": TOOLS}
    if method == "tools/call":
        return call(params)
    return {} if method == "ping" else None


def main():
    for line in sys.stdin:
        request = json.loads(line)
        if "id" not in request:
            continue
        result = respond(request)
        reply = {"result": result} if result is not None else {"error": {"code": -32601, "message": "Unknown method"}}
        print(json.dumps({"jsonrpc": "2.0", "id": request["id"], **reply}), flush=True)


if __name__ == "__main__":
    main()

"""Launcher: picks the bot per store from the first game_state.

Every store runs the Rust bot: Easy (one bot) uses a receding-horizon beam search over stops;
Medium to Nightmare use the fleet planner with randomized priority orders (Medium plans two trips
per bot). bot.py is the fallback if the Rust binary is missing (see NOTES.md).
Answers hello itself, then relays the protocol to the chosen child process.
"""

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RUST = os.path.join(HERE, "rust", "target", "release", "grocerybot")
PYTHON = [sys.executable, "-u", os.path.join(HERE, "bot.py")]
RUST_MIN_BOTS = 1


def main() -> None:
    child = None
    for line in sys.stdin:
        if not line.strip():
            continue
        if child is None:
            try:
                msg = json.loads(line)
            except json.JSONDecodeError:
                continue
            if msg.get("type") == "hello":
                print(json.dumps({"type": "ready", "protocol_version": 1}), flush=True)
                continue
            if msg.get("type") != "game_state":
                continue
            use_rust = len(msg.get("bots", [])) >= RUST_MIN_BOTS and os.access(RUST, os.X_OK)
            cmd = [RUST] if use_rust else PYTHON
            print(f"launcher: {'rust' if use_rust else 'python'} bot", file=sys.stderr, flush=True)
            child = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
            child.stdin.write(json.dumps({"type": "hello", "protocol_version": 1}) + "\n")
            child.stdin.flush()
            child.stdout.readline()  # the child's own "ready"
        child.stdin.write(line if line.endswith("\n") else line + "\n")
        child.stdin.flush()
        try:
            kind = json.loads(line).get("type")
        except json.JSONDecodeError:
            kind = None
        if kind == "game_state":
            reply = child.stdout.readline()
            if not reply.strip():  # child died: all bots wait rather than time out
                reply = json.dumps({"round": json.loads(line).get("round"), "actions": []}) + "\n"
            sys.stdout.write(reply)
            sys.stdout.flush()
        elif kind in ("game_over", "game_end"):
            break
    if child is not None:
        try:
            child.stdin.close()
            child.wait(timeout=2)
        except Exception:
            child.kill()


if __name__ == "__main__":
    main()

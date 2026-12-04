"""Put one-line faults into the port, one at a time, replay every tape on each, and put the
code back. Prints how many calls of each tape the fault makes differ.

    python3 shadow/faults.py

Needs cargo and pgchangeling (`pip install pgchangeling`, or set PGCHANGELING to the
command). The source files are restored, with a fresh modification time so cargo rebuilds
them, even when a build or a replay fails.
"""

from __future__ import annotations

import json
import os
import shlex
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PGCHANGELING = shlex.split(os.environ.get("PGCHANGELING", "pgchangeling"))
BUILD = ["cargo", "build", "--release", "--bin", "pgchangeling-adapter"]
ADAPTER = ["./target/release/pgchangeling-adapter"]
FAULTS = [
    ("src/lib.rs",
     'out.push_str(if dollars == 0 { r"(?:(?P<pynl>\\n)?\\z)" } else { r"(?:\\n?\\z)" });',
     'out.push_str(r"\\z");',
     "`$` no longer matches before a final newline (Rust's `\\z` in place of Python's `$`)"),
    ("src/lib.rs",
     "Ok(i) => out.push_str(tables::TITLE_MAP[i].1),",
     "Ok(_) => out.extend(c.to_uppercase()),",
     "titlecase uses Rust's to_uppercase, not the titlecase table (str.title() of \u01c6)"),
    ("src/lib.rs",
     'class.push_str("iI\\u{130}\\u{131}");',
     "",
     "under (?i), a character class with i stops matching U+0130 and U+0131"),
    ("src/bin/pgchangeling-adapter.rs",
     "|| s.contains(\"__\") {",
     "{",
     "int() of a string accepts __ between digits"),
]


def replay() -> dict[str, tuple[int, int]]:
    """Per tape: (calls that differ from the recording, calls)."""
    subprocess.run(BUILD, cwd=ROOT, check=True, capture_output=True)
    out: dict[str, tuple[int, int]] = {}
    for tape in sorted((ROOT / "shadow").glob("*.jsonl")):
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp) / "report.json"
            subprocess.run([*PGCHANGELING, "replay", str(tape), "--out", str(report),
                            "--", *ADAPTER], cwd=ROOT, capture_output=True)
            data = json.loads(report.read_text(encoding="utf-8"))
        failed = sum(len(g.get("results", [])) for g in data.get("groups", []))
        out[tape.name] = (failed, int(data["calls"]))
    return out


def main() -> int:
    base = replay()
    print("unchanged port")
    for tape, (differ, total) in base.items():
        print(f"  {tape}: {differ} of {total} calls differ")
    for rel, old, new, what in FAULTS:
        path = ROOT / rel
        src = path.read_text(encoding="utf-8")
        if src.count(old) != 1:
            raise SystemExit(f"{rel}: the line for this fault is not there once: {old!r}")
        try:
            path.write_text(src.replace(old, new), encoding="utf-8")
            counts = replay()
        finally:
            path.write_text(src, encoding="utf-8")
            os.utime(path)
        print(what)
        for tape, (differ, total) in counts.items():
            print(f"  {tape}: {differ - base[tape][0]} of {total} calls differ")
    subprocess.run(BUILD, cwd=ROOT, check=True, capture_output=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

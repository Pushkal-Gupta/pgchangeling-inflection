"""Record the audit tape: the two defects the independent audit of December 2026 found
(docs/CHANGELING-RELIABILITY.md in PGoblin), and the classes of input around them.

1. int() of a string refuses more than 4,300 digits (sys.int_max_str_digits), so ordinal and
   ordinalize raise ValueError there. Signs, whitespace and underscores do not count;
   leading zeros and digits of any script do.
2. Case mapping, NFKD and the final sigma rule follow the reference Python's Unicode
   database (src/tables.rs, shadow/gen_unicode_tables.py). Every character that Python
   lowercases, uppercases, titlecases, decomposes to some ASCII, or that is cased,
   case-ignorable or a space, goes through underscore, titleize and camelize, and the
   decomposing ones through transliterate and parameterize.

    python shadow/gen_audit_tape.py <inflection source folder> OUT.jsonl [--coverage]

Record with Python 3.14.7 (Unicode 16.0.0), as the other tapes were.
"""

from __future__ import annotations

import sys
import unicodedata
from contextlib import nullcontext

try:
    from pgchangeling import Recorder, cover, save_tape
except ImportError:
    from pgoblin.changeling import Recorder, cover, save_tape  # type: ignore[no-redef]

COVERAGE = "--coverage" in sys.argv
if COVERAGE:
    sys.argv.remove("--coverage")
sys.path.insert(0, sys.argv[1])
OUT = sys.argv[2]

FNS = ["camelize", "dasherize", "humanize", "ordinal", "ordinalize", "parameterize",
       "pluralize", "singularize", "tableize", "titleize", "transliterate", "underscore"]
SIGMA = "Σ"

# Characters the audit saw differ: new in Unicode 17, or with a case partner new in 17.
AUDIT_CPS = ([0x209D, 0x209E, 0x209F, 0xA7CE, 0xA7CF, 0xA7D2, 0xA7D3, 0xA7D4, 0xA7D5,
              0xA7F0, 0xA7F1] + list(range(0x16E9D, 0x16ED5)))


def calls(inf):
    def call(fn, *args, **kwargs):
        try:
            getattr(inf, fn)(*args, **kwargs)
        except Exception:
            pass

    # 1. The int() digit limit on strings.
    for s in ["1" * 4300, "1" * 4301, "0" * 4300, "0" * 4301, "-" + "1" * 4300,
              "-" + "1" * 4301, "+" + "2" * 4300, " " + "3" * 4300 + "\n",
              "\u0085" + "1" * 4300 + "　", "1_" * 2150 + "1", "1_" * 4300 + "1",
              "٣" * 4300, "٣" * 4301, "9" * 4299 + "１", "1" * 10000,
              "1" * 4301 + "x", "_" + "1" * 4301]:
        call("ordinal", s)
        call("ordinalize", s)

    # 2. Unicode, one character at a time.
    chars = [chr(c) for c in range(0x110000) if not 0xD800 <= c <= 0xDFFF]

    def cased(c):
        return c.islower() or c.isupper() or c.istitle()

    def nfkd_ascii(c):
        return unicodedata.normalize("NFKD", c).encode("ascii", "ignore").decode("ascii")

    def lowers_to_final(s):
        return s.lower()[-1:] == "ς"

    audit = {chr(c) for c in AUDIT_CPS}
    for c in chars:
        if c.isascii() and c not in "\x1c\x1d\x1e\x1f":
            continue
        changes = c.lower() != c or c.upper() != c or c.title() != c.upper()
        decomposes = bool(nfkd_ascii(c))
        ignorable = (not lowers_to_final(c + SIGMA)) if cased(c) else lowers_to_final(
            "A" + c + SIGMA)
        if c in audit or changes or cased(c):
            call("underscore", c)
            call("titleize", c)
            call("camelize", "x_" + c, True)
        if c in audit or decomposes:
            call("transliterate", c)
            call("parameterize", c + "y")
        if c in audit or ignorable or cased(c):
            call("underscore", "A" + c + SIGMA)
            call("underscore", "A" + SIGMA + c)
        if c.isspace() or c.isdecimal():
            call("humanize", c + "x_id")
            call("ordinal", c + "1" + c)


def main() -> int:
    probe = cover.CoverageProbe(["inflection"]) if COVERAGE else None
    rec = Recorder([f"inflection:{f}" for f in FNS],
                   around=probe.during if probe else None)
    with probe.during() if probe else nullcontext():  # the import counts, as in `record`
        rec.__enter__()
    try:
        import inflection

        calls(inflection)
    finally:
        rec.__exit__(None, None, None)
    save_tape(OUT, rec.calls)
    print(f"recorded {len(rec.calls)} call(s), skipped {rec.skipped}", file=sys.stderr)
    if probe is not None:
        report = probe.report()
        cover.write_report(cover.coverage_path(OUT), report)
        print(f"coverage: lines {report['lines'][0]} of {report['lines'][1]}, branches "
              f"{report['branches'][0]} of {report['branches'][1]}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

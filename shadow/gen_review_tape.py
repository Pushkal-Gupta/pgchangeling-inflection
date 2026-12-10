"""Record the review tape: calls aimed at four mutants of the 0.2.2 mutation run that every
other tape let through: three that the blind review (`pgchangeling review`, 2026-12-10)
called equivalent and one that only the adapter's unit tests killed, each of which a
hand-written call tells apart. Each group names the change it
is there to catch. The calls run on the original inside the PGchangeling recorder, with
UNCOUNTABLES kept on each call as state, so the tape holds what inflection really answered.

    python shadow/gen_review_tape.py <inflection source folder> OUT.jsonl [--coverage]

The recorder must be importable: the pgchangeling package, or PGoblin's pgoblin.changeling.
--coverage also writes OUT.coverage.json, branch coverage of inflection inside the calls.
Record with Python 3.14.7, as the other tapes were.
"""

from __future__ import annotations

import sys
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


def calls(inf):
    def call(fn, *args, **kwargs):
        try:
            getattr(inf, fn)(*args, **kwargs)
        except Exception:
            pass

    def with_word(pattern, probes, fns=("singularize",)):
        inf.UNCOUNTABLES.add(pattern)
        try:
            for probe in probes:
                for fn in fns:
                    call(fn, probe)
        finally:
            inf.UNCOUNTABLES.discard(pattern)

    # camelize(..., False) lowercases the first character through a 4-byte buffer
    # (src/lib.rs, camelize, `[0u8; 4]`): first characters of one to four bytes in UTF-8,
    # cased and not, and ones whose lowercase is longer.
    firsts = ["A", "a", "_", "É", "İ", "Α", "€", "ẞ", "Ɐ",
              "\U0001d400", "\U00010400", "\U0001e900", "\U0001f600", "\U00016e40"]
    for first in firsts:
        for rest in ["", "bc", "_de", "x_y_z"]:
            call("camelize", first + rest, False)
            call("camelize", first + rest, True)
            call("camelize", first + rest, uppercase_first_letter=False)

    # A class escape in an UNCOUNTABLES word: Python takes \a \f \n \r \t \v, \x.., \u....
    # and \U........ inside a class and refuses other ASCII letters (src/lib.rs,
    # translate_class, the letters list). \N{...} is left out: the port refuses it, a known
    # divergence the README lists.
    escapes = ["\\a", "\\f", "\\n", "\\r", "\\t", "\\v", "\\x41", "\\u0041", "\\U00000041",
               "\\q", "\\e", "\\z", "\\y", "\\B", "\\Z", "\\A"]
    words = ["cats", "xas", "xAs", "x\ns", "x\ts", "x\rs", "x\x07s", "x\x0bs", "x\x0cs",
             "xqs", "xbs"]
    for esc in escapes:
        with_word(f"x[{esc}]s", words)
        with_word(f"x[^{esc}]s", words)
        with_word(f"x[{esc}b]s", words)

    # \d and \s in a class do not add the dotted and dotless i forms that a case-insensitive
    # class needs only when it holds an i-like member; \w holds them already
    # (src/lib.rs, translate_class, has_i).
    probes = ["is", "Is", "İs", "ıs", "1s", "as", "a is", " s", "cats", "١s"]
    for cls in ["[\\d]s", "[\\s]s", "[^\\d]s", "[^\\s]s", "[\\w]s", "[^\\w]s", "[\\d\\s]s",
                "[\\da]s", "[\\sb]s"]:
        with_word(cls, probes)

    # ordinalize of an int at the 4,300-digit limit of str() and one below it: the limit
    # holds at exactly 4,300 (src/bin/pgchangeling-adapter.rs, ordinalize, `>`). An int of
    # more digits cannot be written as JSON, so the tape stops at the limit.
    for digits in (4299, 4300):
        for n in (int("7" * digits), -int("1" * digits), int("1" + "0" * (digits - 1))):
            call("ordinalize", n)
            call("ordinal", n)

    # End on the built-in set, as the edge tape does.
    call("singularize", "cats")


def main() -> int:
    probe = cover.CoverageProbe(["inflection"]) if COVERAGE else None
    rec = Recorder([f"inflection:{f}" for f in FNS], state=["inflection:UNCOUNTABLES"],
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

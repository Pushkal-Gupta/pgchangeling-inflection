"""Record the kill tape: calls aimed at the mutants of the port that every other tape let
through (`goblin changeling mutate`, December 2026). Each group names the change it is
there to catch. The calls run on the original inside the PGchangeling recorder, with
UNCOUNTABLES kept on each call as state, so the tape holds what inflection really answered.

    python shadow/gen_kill_tape.py <inflection source folder> OUT.jsonl [--coverage]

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

    # ordinal and ordinalize: the character just past the nine of each block of decimal
    # digits (':' after the ASCII digits) is not a digit, so int() refuses it
    # (src/lib.rs, py_decimal_digit, `d < 10`).
    import unicodedata
    zeros = [c for c in range(0x110000) if unicodedata.decimal(chr(c), None) == 0]
    for z in zeros:
        ch = chr(z + 10)
        for value in [ch, "1" + ch, ch + "1"]:
            call("ordinal", value)
            call("ordinalize", value)

    # parameterize: separators whose repeats overlap, whose characters differ from the text
    # at the ends, that end in a newline or in a character of more than one byte
    # (collapse_repeats, occurrences, trim_separator).
    for string, sep in [("abbabb", "ab"), ("--a", "-"), ("a--", "-"), ("a", "a"),
                        ("abab", "ab"), ("a ", "\\n"), ("aaabb", "aab"), ("a", "\U0001f600"),
                        ("!a", "x\U0001f600"), ("a!", "\U0001f600x"), ("a!b", "\u00e9\u00e9")]:
        call("parameterize", string, sep)
    import random
    rnd = random.Random(20261209)
    seps = ["a", "b", "aa", "ab", "ba", "aab", "aba", "abab", "abb", "aaab", "abaab", "-",
            "--", "-a", "a-", "\\n", "-\\n", "\\n-", "a\\n", "\\n\\n", "\\t", "\u00e9",
            "\u00e9\u00e9", "a\u00e9", "\u00e9a", "\U0001f600", "x\U0001f600", "\U0001f600x",
            "A", "aB", "Ab", "\\g<0>", "a\\g<0>", "\\g<0>a"]
    for _ in range(4000):
        if rnd.random() < 0.6:
            sep = rnd.choice(seps)
        else:
            sep = "".join(rnd.choice("ab-") for _ in range(rnd.randint(1, 4)))
        string = "".join(rnd.choice("aabbAB- \n!_") for _ in range(rnd.randint(0, 12)))
        call("parameterize", string, sep)

    # Separators of two to five letters over a and b, whose head (all but the last
    # character) repeats inside itself, so the failure table of the head search matters;
    # the text is mostly the same two letters.
    import itertools
    heads = ["".join(h) for n in range(1, 5) for h in itertools.product("ab", repeat=n)]
    for _ in range(3000):
        sep = rnd.choice(heads) + rnd.choice("ab")
        string = "".join(rnd.choice("aaabbb-") for _ in range(rnd.randint(4, 16)))
        call("parameterize", string, sep)
    # Separators that keep the matched text (\g<0>), with text that ends in a newline, so the
    # separator can stand just before the final newline; and separators that end in a
    # character of more than one byte.
    tails = ["\\g<0>", "x\\g<0>", "\\g<0>x", "\\g<0>\u00e9", "\u00e9\\g<0>", "\\g<0>\\g<0>",
             "\\g<0>\n", "\n", "\n\n", "\\n", "\\g<0>\u00e9\u00e9", "\u00e9\\351"]
    for _ in range(2000):
        sep = rnd.choice(tails)
        string = "".join(rnd.choice(["\\g<0>", "\\", "x", "a", "\n", " ", "<", ">", "g", "0",
                                     "\u00e9"]) for _ in range(rnd.randint(1, 8)))
        call("parameterize", string, sep)
    call("parameterize", "x\\g<0>\n", "\\g<0>")

    # A character class whose first member is `]`: what follows it is still inside the class,
    # so `&&` and `~~` there are characters, not the regex crate's class operators
    # (src/lib.rs, translate_class, `first`).
    for pattern in ["[]&&x]s", "[]~~x]s", "[]&&]s", "[^]&&x]s", "[]a&&b]s"]:
        with_word(pattern, ["a&s", "a~s", "a]s", "ax", "axs", "abs", "a&&s", "cats", "a^s"])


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

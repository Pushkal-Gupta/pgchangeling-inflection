"""Record the edge tape: hand-picked calls aimed at the code the other tapes left untested.

Each group below names the part of the port it reaches. The groups were written after a
mutation run of the port (`pgchangeling mutate`) showed changes no other tape noticed. The
calls run on the original inside the PGchangeling recorder, with UNCOUNTABLES kept on each
call as state, so the tape holds what inflection really answered.

    python shadow/gen_edge_tape.py <inflection source folder> OUT.jsonl [--coverage]

The recorder must be importable: the pgchangeling package, or PGoblin's pgoblin.changeling.
--coverage also writes OUT.coverage.json, branch coverage of inflection inside the calls.
Record with Python 3.14.7: the answers on non-ASCII text follow its Unicode tables.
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
TEXT_FNS = ["camelize", "humanize", "pluralize", "singularize", "tableize", "titleize",
            "underscore"]


def calls(inf):
    def call(fn, *args, **kwargs):
        try:
            getattr(inf, fn)(*args, **kwargs)
        except Exception:
            pass

    # Truthiness of uppercase_first_letter, and pluralize of values that are not strings.
    flags = [None, False, True, 0, 1, -1, 0.0, -0.0, 2.5, "", "x", "0", [], [0], {}, {"a": 1}]
    for flag in flags:
        call("camelize", "ab_cd", flag)
        call("camelize", ["x"], flag)
        call("camelize", [], flag)
        call("camelize", [1], flag)
        call("camelize", {"a": 1}, flag)
    for value in [None, False, True, 0, 1, 0.0, -0.0, 0.5, "", [], [""], {}, {"a": 1}]:
        call("pluralize", value)

    # ordinal and ordinalize: ints, floats (int() of a float, str() of a float) and strings.
    ints = list(range(-5, 231)) + list(range(990, 1131))
    for k in range(3, 31):
        for j in (-13, -12, -11, -1, 0, 1, 2, 3, 11, 12, 13, 21, 111):
            ints.append(10**k + j)
    ints += [2**63 - 1, 2**63, 2**64 - 1, 2**64, 2**64 + 11, -(2**63), -(2**63) - 1,
             10**300 + 12, -(10**300) - 3, 7 * 10**399 + 13]
    floats = [0.0, -0.0, 1.0, -1.0, 1.5, 2.5, 11.5, 12.9, 13.0, 101.0, 112.0, 0.1, 0.5, 1e-4,
              1e-5, 1.5e-5, 123456.789, 1e15, 1e16, 1e17, 9.999999999999998e15,
              1.2345678901234567e16, 5e-324, 2.2250738585072014e-308, 1.7976931348623157e308,
              9e18, 8.999999999999999e18, 9.000000000000001e18, 9.223372036854776e18, 1e19,
              1.8446744073709552e19, 1e20, 1e21, 1e22, 1e23, 3.14e30, 2.0**53, 2.0**53 + 2,
              2.0**60, 2.0**62 + 2.0**10, 2.0**63, 2.0**64, 2.0**70, 2.0**100 + 2.0**48,
              1.2e30, 1e100, 1e300, 1.23e10, 123e-10]
    floats += [-f for f in floats if f]
    strings = ["0", "00", "007", "+1", "-1", "+-1", "--1", " 12 ", "\t13\n", "1_2", "1_1_3",
               "_1", "1_", "1__2", "+_1", "-_1", "_", "-", "+", "", " ", "1 2", "a", "A",
               "1a", "a1", "z", "Z", "0x10", "1.5", "1e3", "12.0", "\x0b11\x0c",
               "\u2003112\u2003", "\u00a0113\u00a0", "\u3000 13", "\u200b13", "9" * 40,
               "1" + "0" * 50 + "_1", "\x1c5\x1f",
               "\x1d21\x1e", "\x8511\x85", "\u180e5", "\u20285\u2029"]
    for value in ints + floats + strings + [True, False, None, [], {}, [1]]:
        call("ordinal", value)
        call("ordinalize", value)

    # parameterize: separators are re.sub templates (escapes, octal, group references).
    seps = ["-", "_", "", "__sep__", "--", "-_", "x", "xx", ".", "..", "*", "+", "?", "|",
            "(", ")", "[", "]", "{", "}", "^", "$", "\\\\", "\\n", "\\t", "\\a", "\\b",
            "\\f", "\\r", "\\v", "\\0", "\\00", "\\000", "\\07", "\\08", "\\077", "\\0777",
            "\\1", "\\8", "\\9", "\\10", "\\18", "\\81", "\\101", "\\141x", "\\176",
            "\\177", "\\200", "\\377", "\\400", "\\777", "\\1234", "\\12", "\\q", "\\Q",
            "\\z", "\\-", "\\.", "\\ ", "\\\u00e9", "\\", "a\\", "\\g<0>", "\\g<00>",
            "\\g<000>", "\\g<01>", "\\g<1>", "\\g<10>", "\\g<a>", "\\g<a1>", "\\g<_>",
            "\\g<_1>", "\\g<1a>", "\\g<\u00e9>", "\\g<a-b>", "\\g<a b>", "\\g<>", "\\g<",
            "\\g<0", "\\g", "\\g0", "\\gx", "\\g<\u0663>", "\\g<a\u0663>", "\\g<\u01c5>",
            "\\g<\u00b2>", "\\g<a\u00b2>", "-\\g<0>-", "<\\g<0>>", "\u00e9", "\u0130",
            "\u212a", "\u00df", "--x", "-x-"]
    texts = ["Donald E. Knuth", "a  b", "a--b", "-a-", "", "\u00c6r\u00f8 x", "x__y",
             "Hello, World!", "a -- b", "a\nb"]
    for sep in seps:
        for text in texts:
            call("parameterize", text, sep)

    # Python word characters, \b and '? in titleize, context lowering, 4-byte characters.
    words = ["'a", "a'b", "''a", "x 'y z", "'1", "_'a", "a 'b'c", "it's", "rock 'n' roll",
             "a\U0001f600b", "\U0001f600x", "x \U0001f600", "\U0001d7d8a", "a\U00010400b",
             "A\u0130", "x\u0130y", "\u0130x", "A\u03a3", "\u0391\u03a3 \u03a3",
             "\u03a3\u0391\u03a3", "a\u03a3.", "\u01c6emal", "\u01c5 x", "\ufb01x",
             "\u00dfa", "a_id", "A_ID", "Ab_Cd", "x_y_id\n", "\u0130d_id", "id", "_id",
             "__id", "a_id_id", "\u0131d", "\u02bca", "a\u0301b", "1a", "a1b", "\u2160x"]
    for word in words:
        for fn in TEXT_FNS + ["dasherize", "transliterate"]:
            call(fn, word)

    # Rule classes under (?i): the dotted capital I, the dotless i and other case folds,
    # in front of every ending a rule looks at.
    ends = ["ves", "fe", "f", "y", "ies", "ses", "sis", "xes", "x", "ches", "oes", "o",
            "ice", "ouse", "ix", "ex", "us", "ss", "is", "ox", "oxen", "um", "a", "ta",
            "zzes", "z", "quy", "ies\n", "es", "s", ""]
    for x in ["\u0130", "\u0131", "\u212a", "\u017f", "i", "I", "k", "K", "s", "S"]:
        for e in ends:
            for word in (x + e, "a" + x + e, x + "v" + e):
                for fn in ("pluralize", "singularize"):
                    call(fn, word)

    # UNCOUNTABLES holding patterns, as a caller may add them (singularize searches them).
    patterns = ["[a-k]x", "[^a]q", "i", "[\u0130]n", "[a\\-z]w", "[a-]y", "[-a]v", "\\w+ish",
                "[x-z]u", "[\\d]9", "[h-j]p", "[\\w]j", "(?:fo|ba)r", "\u0131m", "K+t"]
    probes = ["fx", "lx", "bq", "aq", "i", "xi", "\u0130", "\u0131", "\u0130n", "in", "In",
              "\u0131n", "-w", "aw", "mw", "-y", "ay", "by", "-v", "av", "cv", "foolish",
              "ish", "a ish", "yu", "wu", "19", "a9", "\u0663" + "9", "ip", "\u0130p",
              "\u0131p", "Ip", "kp", "jj", "\u00e9j", "foor", "bar", "for", "\u0131m",
              "im", "Im", "\u0130m", "Kt", "kt", "\u212at", "kkt", "dogs", "people"]
    added = []
    for pattern in patterns:
        inf.UNCOUNTABLES.add(pattern)
        added.append(pattern)
        for probe in probes:
            for fn in ("singularize", "pluralize", "tableize"):
                call(fn, probe)
    for pattern in added:
        inf.UNCOUNTABLES.discard(pattern)

    # Second round, after the first edge tape: '^' right after a negated class's '^',
    # patterns with '$' before more text, a quote at the end of a word, and cased
    # characters that are not word characters (str.title() and \b disagree on them).
    for word in ["^y", "a^y", "^ves", "^ies", "^fe", "^ses", "^ouse", "^ice", "^x"]:
        for fn in ("pluralize", "singularize"):
            call(fn, word)
    for pattern in ["z$", "(?:qu|x)$", "a$|b", "a$|dogs", "[a-c-e]x", "[a-c-]y"]:
        inf.UNCOUNTABLES.add(pattern)
        for probe in ["z", "az", "a z", "qu", "x", "ax", "a", "b", "ab", "zz", "dogs",
                      "bx", "dx", "ex", "-x", "fx", "by", "-y", "dy"]:
            call("singularize", probe)
        inf.UNCOUNTABLES.discard(pattern)
    # Third round: a range followed by '-' in a class, before an ending a rule changes.
    # Then patterns whose first match is not at a word boundary but a later one is.
    for pattern in ["[a-c-e]xes", "-xes", "[b-]?xes", "x*es", "\\W?boxes"]:
        inf.UNCOUNTABLES.add(pattern)
        for probe in ["dxes", "bxes", "-xes", "exes", "fxes", "cxes", "a-xes", "ab-xes",
                      "foxes", "-boxes", "a-boxes", "aboxes", "boxes"]:
            call("singularize", probe)
        inf.UNCOUNTABLES.discard(pattern)
    for word in ["a'", "it'", "x y'", "rock 'n'", "'", "''", "a''", "\u24d0b", "a\u24d0",
                 "x \u24d0b", "\u24d0\u24d1c", "\u0345a", "a\u0345b", "\u00aax", "x\u00aa",
                 "\u02b0a", "a\u2071b"]:
        for fn in ("titleize", "humanize", "underscore", "camelize"):
            call(fn, word)

    # Fourth round, from release testing (pgchangeling qa) and a fuzz of pattern words:
    # singularize searches r'(?i)\b(%s)\Z', so a word's alternatives and parentheses stay
    # inside one group, and Python's own syntax applies (\b, scoped flags, comments, {,n},
    # a literal {, escapes, classes holding [, ], &&, ~~). Before the fix, 666 of the 1,136
    # calls below failed on the port (33 of the 48 words), 92 of them by a panic.
    for pattern in ["c|zz", "x)(", "\\b", "a\\b", "(?i:c)ats", "(?-i:C)ats", "(?#c)",
                    "[\\b]", "a{,2}", "x{}", "x{a}", "s{1}", "a$|s$", "[]s]", "[a&&b]s",
                    "[[]s", "[~~]s", "c[^\\W]ts", "\\Ws", "(?P<n>c)ats", "a{1,2}?", "s+?",
                    "[\\<]s", "\\0", "c\\-?ats", "\\\u0130s"]:
        inf.UNCOUNTABLES.add(pattern)
        for probe in ["cats", "Cats", "dogs", "x", "x{}", "x{a}", "a&s", "~s", "[s", "]s",
                      "-s", "ss", "\u0130s", "a cats"]:
            for fn in ("singularize", "pluralize", "tableize"):
                call(fn, probe)
        inf.UNCOUNTABLES.discard(pattern)
    # Words Python refuses as patterns: singularize raises PatternError. (pluralize and
    # tableize answer in Python and not in the port: README, "Known divergences".)
    for pattern in ["[ab", "[a\\", "[a-", "a\\", "\\", "(?#c", "(?x) c", "(?i)x", "a**",
                    "a{2}*", "a+*", "a?*", "a*?*", "a{2,1}", "(?<n>c)", "[]", "s$*", "\\b?",
                    "^+", "\\pL", "\\q", "[\\q]"]:
        inf.UNCOUNTABLES.add(pattern)
        for probe in ["cats", "x"]:
            call("singularize", probe)
        inf.UNCOUNTABLES.discard(pattern)
    # Fifth group, from the mutation run of release testing: repeats in braces, a literal
    # brace, a repeat after a comment, an empty comment and an escape inside one, an escaped
    # four-byte character, and \0 with zero to three octal digits after it.
    for pattern in ["x{1,}s", "x{2}s", "x{as", "x{2,2}s", "x(?#c)*s", "(?#)", "?#\\)",
                    "\\\U0001f600s", "x\\012s", "x\\0123s", "x\\07s", "x\\08s", "x\\0s",
                    "\\0x"]:
        inf.UNCOUNTABLES.add(pattern)
        for probe in ["xxs", "xxxs", "xs", "x{as", "s", "\U0001f600s", "x\ns", "x\n3s",
                      "xSs", "x\x07s", "x\x008s", "x\x00s", "\x00x", "x\x01s", "x\x0b2s",
                      "x\x012s", "cats"]:
            call("singularize", probe)
        inf.UNCOUNTABLES.discard(pattern)
    # A named group `(?<n>` after a `=`: Python refuses it, and so must the port.
    inf.UNCOUNTABLES.add("=xy(?<n>c)")
    call("singularize", "cats")
    inf.UNCOUNTABLES.discard("=xy(?<n>c)")
    # End on the built-in set: a replay that sets the state from each call (the white-box
    # replay of pgchangeling qa) leaves the last call's set in place for the next tape.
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

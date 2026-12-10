# pgchangeling-inflection

[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)

A Rust port (crate `pgchangeling-inflection`) of the Python package
[inflection](https://pypi.org/project/inflection/) 0.5.1: `camelize`, `dasherize`,
`humanize`, `ordinal`, `ordinalize`, `parameterize`, `pluralize`, `singularize`,
`tableize`, `titleize`, `transliterate` and `underscore`. It is proved by replaying 57,915
calls recorded from the Python original. It is a worked example of
[PGchangeling](https://changeling.pgremlin.com), the replay check in PGoblin
([pgremlin.com](https://pgremlin.com)): record what the old code really did, replay it on
the new code, fix the biggest group of differences, repeat. The replay tool is public as
[pgchangeling](https://github.com/Pushkal-Gupta/pgchangeling). The sibling examples are
[pgchangeling-pep440-rs](https://github.com/Pushkal-Gupta/pgchangeling-pep440-rs) (Python
to Rust), [pgchangeling-humanize-go](https://github.com/Pushkal-Gupta/pgchangeling-humanize-go)
and [pgchangeling-timeparse-go](https://github.com/Pushkal-Gupta/pgchangeling-timeparse-go)
(Python to Go), and [pgchangeling-semver-ts](https://github.com/Pushkal-Gupta/pgchangeling-semver-ts)
(Python to TypeScript).

The crate was called `shapeshift-inflection` until 0.1.0; that name's last release,
0.1.1, only re-exports this crate.

## Use it

The crate is [`pgchangeling-inflection`](https://crates.io/crates/pgchangeling-inflection)
on crates.io:

```sh
cargo add pgchangeling-inflection
```

```rust
use pgchangeling_inflection::{camelize, ordinalize, parameterize, pluralize, singularize, underscore};

assert_eq!(pluralize("octopus"), "octopi");
assert_eq!(singularize("people"), "person");
assert_eq!(camelize("device_type", true).unwrap(), "DeviceType");
assert_eq!(underscore("HTMLTidyGenerator"), "html_tidy_generator");
assert_eq!(parameterize("Donald E. Knuth", "-").unwrap(), "donald-e-knuth");
assert_eq!(ordinalize(1003), "1003rd");
```

This example is the crate's doctest, so `cargo test` checks it. Functions that can raise in
Python return `Result<_, PyError>`, where `PyError` names the Python exception type. The
port's page on the PGchangeling site, with its match rate and how to replay the tapes, is
<https://changeling.pgremlin.com/ports/inflection>.

## Quick start

To work on the port, you need a stable Rust toolchain with Cargo (edition 2021).

```sh
git clone https://github.com/Pushkal-Gupta/pgchangeling-inflection
cd pgchangeling-inflection
cargo test
```

`cargo test` runs the unit tests in `src/lib.rs` and `tests/inflection.rs`. The tapes are
replayed with PGchangeling (`pip install pgchangeling`), as the next sections show.

## What was ported

The port keeps the Python behaviour that comes from `re` and `str`: `$` also matches before
a final newline, `(?i)` treats U+0130 and U+0131 as forms of `i`, `\w`, `\d` and `\s` are
Python's word, digit and space characters, `str.lower()` keeps Python's final sigma rule,
`titleize` uses titlecase mappings, and a `\g<name>` in a `parameterize` separator is
checked as Python checks an identifier.

The reference Python is 3.14.7, whose Unicode database is 16.0.0. Every Unicode table the
port reads comes from it: case mappings (lower, upper and title), Cased and
Case_Ignorable, what NFKD leaves in ASCII (for `transliterate`), `str.isalnum()`,
`str.isdecimal()`, `str.isspace()`, identifier characters, and the decimal digits `int()`
reads. They are in `src/tables.rs`, written by `shadow/gen_unicode_tables.py` from that
Python's `str` methods and `unicodedata`, and `./verify.sh --full` checks the file against
the Python code point by code point. So the answers do not move with the Rust toolchain or
a crate's Unicode version. Up to 0.2.1 case mapping came from Rust's standard library and
NFKD from unicode-normalization, both Unicode 17.0 with Rust 1.99.0, and the port answered
differently from its reference for characters new in Unicode 17 (below). A user on another
Python version may see different answers for characters that version's Unicode database
treats differently.

The original's `UNCOUNTABLES` is a mutable module global. Here the built-in set is fixed,
and `pluralize_with`, `singularize_with` and `tableize_with` take an `Uncountables` set in
its place, so a caller can reproduce a changed global. The rule lists are still fixed.

`ordinal` and `ordinalize` in the crate take an `i64`, and Python's take any number or
numeric string, so for these two the adapter does part of the work. An int that fits in
an `i64` goes through the crate's `ordinal` and `ordinalize`. For anything else (a string,
a float, a bool, or an int outside `i64`) the adapter reads the number itself as Python's
`int()` would, raising the same errors (the 4,300-digit limit included), passes only its
remainder mod 100 to the crate's `ordinal_suffix_mod100`, and for `ordinalize` writes the
number's text itself. So on those arguments the tapes check the adapter's reading of the number,
not the crate's `ordinal` and `ordinalize`. `pgchangeling api` (run on Python 3.14.7; the
report is `shadow/api.json`) found this by knocking each function out: 2 of 2,000 `ordinal`
calls and 9 of 1,541 `ordinalize` calls still matched without the crate's function. Its
line for the whole API:

API coverage: 12 of 12 public callables of the original ported, 12 called by name on a tape

## Proof

A tape is a file of calls recorded from the original Python library while it ran: each
line holds one call with its arguments and either its result or the name of the exception
it raised. Replaying a tape sends every call to the port, through a small adapter program
(`src/bin/pgchangeling-adapter.rs`), and compares the answers. The tapes are the
specification: when the port and the original disagree, the original's recorded answer is
the right one. Everything below is recorded in
[`shadow/verification.json`](shadow/verification.json), and one command checks it:

```sh
./verify.sh
```

It runs `cargo test`, builds the adapter, replays every tape with PGchangeling and checks
each tape's SHA-256, call count and matched count against `shadow/verification.json`
(`pgchangeling manifest check`; `pip install pgchangeling` first). `./verify.sh --full`
also records the tapes again from inflection 0.5.1 in a fresh environment, compares them
with the ones in `shadow/`, and prints the coverage below.

### Known divergences

On the tapes in `shadow/` and `shadow/qa/`, none; the plain suite tape in
`shadow/superseded/` keeps its two expected ones (below). Two more are known from calls no
tape holds:

- An `UNCOUNTABLES` set that holds a word which is not a valid regular expression, such
  as `"("`. The original's `pluralize` and `tableize` only compare words against the set,
  so they still answer (`pluralize("dog")` is `"dogs"`); the port's `Uncountables::new`
  refuses such a set with `PatternError`, so the adapter raises it for those calls. The
  original's `singularize` compiles the words one at a time, in the set's iteration order,
  and answers as soon as one matches, so it raises `PatternError` only if it reaches the
  invalid word first; the port raises it for any call with that set. With
  `UNCOUNTABLES = {"", "(", "\u017f", "\u03c3"}`, `singularize("people")` is `"people"` in
  Python (on each of the hash seeds 0 to 40: the empty word comes first and matches) and
  `PatternError` in the port.
- An `UNCOUNTABLES` word that uses pattern syntax the `regex` crate does not have:
  lookarounds (`(?=`, `(?!`, `(?<=`, `(?<!`), atomic groups (`(?>`), backreferences
  (`\1`, `(?P=name)`), `\N{name}`, possessive repeats (`a*+`), the flags `a` and `L`, and
  octal escapes other than `\0`. Python's `singularize` answers; the port raises
  `PatternError`. `\b` and `\B` inside such a word use the crate's word characters,
  which differ from Python's only outside letters, numbers and `_` (marks, connector
  punctuation). Under `(?i)`, a non-ASCII character in such a word matches its case
  partners by the `regex` crate's simple case folding (Unicode 16.0 in regex-syntax
  0.8.12, the version `Cargo.lock` holds), not by Python's own folding. A fuzz of 32,000
  random pattern words, each tried with `singularize` on eleven words, found 41 words that
  differ, all of these kinds; before the fix the adapter panicked within the first 13
  words of each of its eight batches.

Three divergences were found by an independent audit of 0.2.1 (December 2026), which
replayed 857,769 calls it generated itself, with seeds the port never used and a sweep of
every code point of planes 0 to 3, recorded on Python 3.14.7. 0.2.2 fixes them, with a test
for each in `tests/inflection.rs` or the adapter, and the calls around them on
`shadow/audit-tape.jsonl` (215 of its 33,963 calls failed on 0.2.1):

- **The 4,300-digit limit of `int()`.** Python's `int()` refuses a string of more than
  4,300 digits (`sys.int_max_str_digits`) with `ValueError`, so `ordinal("1" * 4301)` and
  `ordinalize` of it raise; the adapter, which reads strings for these two functions
  itself (the crate's `ordinal` takes an `i64`), answered `"th"`. Signs, whitespace and
  `_` separators do not count towards the limit; leading zeros and digits of any script do.
  `ordinalize` of an int over 4,300 digits now raises too, as Python's `str()` of it does
  (a tape cannot hold such an int, so an adapter unit test checks it). 34 of the audit's
  calls.
- **Unicode 17 tables against a Unicode 16 reference.** Case mapping came from Rust's
  standard library and NFKD from unicode-normalization, both Unicode 17.0, so characters
  new in Unicode 17 changed case or decomposed in the port and not in Python 3.14.7:
  `underscore("\u{a7ce}")` gave `"\u{a7cf}"`, `transliterate("\u{209d}")` gave `"w"`
  (Python: `""`). 148 of the audit's calls, and 139 more on the audit tape where the
  final sigma rule read a Unicode 17 Cased or Case_Ignorable property (`underscore("A\u{295}\u{3a3}")`:
  Python `"a\u{295}\u{3c2}"`, 0.2.1 `"a\u{295}\u{3c3}"`). All tables now come from the
  reference Python (above), and the crate no longer depends on unicode-normalization.
- **A repeated flag in a scoped group.** Python reads `(?ii:c)` in an `UNCOUNTABLES` word
  as `(?i:c)`; the `regex` crate refuses the repeat, so the port raised `PatternError`.
  The translator now keeps one copy of each flag on each side of the `-`. 48 of the
  audit's calls.

Three divergences were found and fixed by release testing (below), and
`tests/inflection.rs` holds a test for each:

- `ordinal` and `ordinalize` of a string of non-ASCII decimal digits
  ([pgchangeling-inflection#1](https://github.com/Pushkal-Gupta/pgchangeling-inflection/issues/1)):
  the original answers `ordinal("٣")` (an Arabic-Indic three) with `"rd"`, and the
  port raised `ValueError`, because Rust's `to_digit` reads ASCII digits only. The port
  now reads every character Python's `int()` reads as a digit, from a table of the 76 runs
  of ten decimal digits generated from Python 3.14.7 (`src/tables.rs`). 30 calls on six
  release-testing tapes failed before the fix.
- `parameterize` with a long separator. The port built two regular expressions from the
  separator, as Python does: from about 100 KB of separator the pattern no longer
  compiled and the adapter panicked, and with 4,000 characters one call took 5.0 s.
  Python answers, slowly (30 to 63 s for the 100 KB separators of the security probe).
  The port now matches the separator as text, in linear time, with the same answers; the
  probe's 100 KB separators are answered within 1 s, and 20 pattern cases hold the
  result to Python's.
- `UNCOUNTABLES` words read as Python patterns. `singularize` searches each word as
  `r'(?i)\b(%s)\Z'`, inside one group; the port left the group out and translated the
  word with a translator written for the library's own patterns. With `c|zz` in the set,
  `singularize("cats")` is `"cat"` in Python and was `"cats"` in the port; `x)(` and
  `(?i:c)ats` are valid in Python and were refused; `a**`, `(?x) c` and `\pL` are refused
  by Python and were accepted; and `[ab`, `\b` or `[a-` in the set made
  `Uncountables::new` panic (the adapter exited). The port now wraps the word in a group
  and translates Python's syntax: `\b`, scoped flags, comments, `{,n}`, a literal `{`,
  escaped punctuation, `\0`, classes that start with `]` or hold `[`, `&&` or `~~`, and
  Python's errors (an unterminated class or escape, a global flag after the start, a
  repeat of a repeat or of an assertion, an unknown escape). 666 of the 1,136 calls added
  to the edge tape for it failed before the fix, 92 of them by a panic.

Two more were found and fixed while the first proof was put together, each by calls of
the edge tape, and `tests/inflection.rs` holds a test for each:

- A `\g<name>` separator whose name Python refuses as an identifier (`\g<a²>`, a
  superscript two) is a `PatternError` in Python, and the port gave `IndexError`, because
  Rust's `is_alphanumeric` accepts more than Python's identifier rules. The port now uses
  XID_Start and XID_Continue, as Python does. 10 edge calls failed before the fix.
- `singularize` searches each uncountable word as `r'(?i)\b(%s)\Z'`. The port checked
  only that the character before its leftmost match was not a word character; Python's
  `\b` also needs a word character after it, and its search goes on to later starts. With
  `[a-c-e]xes` in the set, `singularize("-xes")` is `"-x"` in Python and was `"-xes"` in
  the port. The port now checks both sides and tries every start. 9 edge calls failed
  before the fix.

### Tapes

All tapes were recorded from inflection 0.5.1 on Python 3.14.7. Replayed with
`pgchangeling replay`:

| Tape | Calls | Where the calls came from | Match |
|---|---|---|---|
| `shadow/suite-state-tape.jsonl` | 736 | the original's test suite, each call with the value of `UNCOUNTABLES` as it stood before the call | 736 of 736 |
| `shadow/random-tape.jsonl` | 4,000 | `shadow/gen_random_tape.py`, seed 7: random words and strings, including non-ASCII letters, newlines and wrong argument types; 268 of them end in an exception in the original | 4,000 of 4,000 |
| `shadow/edge-tape.jsonl` | 8,903 | `shadow/gen_edge_tape.py`: hand-picked calls aimed at what the mutation runs below showed untested (truthiness of arguments, ordinals of floats and of ints and strings of every size and shape, `parameterize` separators with every escape and group reference, quotes, word boundaries and cased characters that are not word characters in `titleize`, the dotted and dotless I before every ending the rules look at, and `UNCOUNTABLES` holding patterns, in Python's pattern syntax too), each with `UNCOUNTABLES` as state | 8,903 of 8,903 |
| `shadow/audit-tape.jsonl` | 33,963 | `shadow/gen_audit_tape.py`: the defects of the December 2026 audit and the inputs around them: `ordinal` and `ordinalize` of strings past the 4,300-digit limit of `int()` (signs, whitespace, `_` separators, leading zeros, other scripts' digits); every character Python 3.14.7 lowercases, uppercases or titlecases, or that is cased, through `underscore`, `titleize` and `camelize`; every character whose NFKD leaves ASCII through `transliterate` and `parameterize`; every cased or case-ignorable character before and after a capital sigma; every space and decimal digit through `humanize` and `ordinal` | 33,963 of 33,963 |
| `shadow/kill-tape.jsonl` | 9,514 | `shadow/gen_kill_tape.py`: calls aimed at the mutants of the December 2026 mutation run that no other tape caught (`ordinal` of the character just past each block of decimal digits; `parameterize` with separators whose heads repeat inside themselves, that keep the matched text with `\g<0>`, that stand before a final newline or end in a character of more than one byte, 9,000 of them from a seeded random choice; `UNCOUNTABLES` words with a class whose first member is `]`), each with `UNCOUNTABLES` as state | 9,514 of 9,514 |
| `shadow/review-tape.jsonl` | 799 | `shadow/gen_review_tape.py`: calls aimed at four mutants of the 0.2.2 mutation run that every other tape let through (`ordinal` and `ordinalize` of ints of 4,299 and 4,300 digits; `camelize(..., False)` of a first character of one to four bytes; `UNCOUNTABLES` words with a class holding an escape such as `\n`, `\x41` or `\q`, or holding `\d`, `\s` or `\w`, tried on words with `i`, `I` and the dotted and dotless I), each with `UNCOUNTABLES` as state | 799 of 799 |
| `shadow/superseded/suite-tape.jsonl` | 736 | the same suite calls without the recorded state | 734 of 736 |

The two calls of the plain suite tape that differ are expected: they come from a test that
adds a word to the original's uncountable list before calling `singularize`, and without
the recorded state the port uses its built-in list. The state tape holds the same calls
with the list, and the adapter uses that set when a call carries it. The edge tape is new;
its first 7,262 calls are the first round, the 265 after them came from the three later
mutation runs, and the last 1,376 from release testing (uncountable words read as Python
patterns, below).

The plain suite tape sits in `shadow/superseded/`, out of the `shadow/*.jsonl` set that
release testing replays, because two of its answers depend on a global it never recorded;
every one of its calls is on the state tape with that global. It is kept, byte for byte,
for `./verify.sh --full`, which records it again.

### Comparison rules

- Results compare as JSON values: strings exactly, ints exactly, an int and a float or two
  floats within `math.isclose` (relative 1e-9), lists and dicts item by item. Nearly every
  recorded result is a string; the few others are the falsy non-strings `pluralize`
  returns unchanged (0, 0.0, False, [], {}) and None.
- None must be None. Exceptions match by type name (`ValueError`, `TypeError`,
  `IndexError`, `PatternError` and the rest), not by message.
- A call that carries `UNCOUNTABLES` as state is answered with exactly that set.
- Calls whose arguments or result do not survive JSON are skipped by the recorder; none
  of these tapes skipped one.

### Coverage of the original

Each tape was recorded again with `--coverage` (branch coverage with coverage.py 7.18.0,
measured only inside recorded calls and during the import) into a scratch directory. The
random and edge tapes came back byte for byte the same, and so did the plain suite tape
with `PYTHONHASHSEED=155930` (the tests walk a set, whose order follows the hash seed),
once the `"state": null` field the current recorder adds is left out. The seed of the state
tape was not kept: re-recorded, it holds the same 736 lines, 8 of them in another order.

| Tape | Lines | Branches |
|---|---|---|
| suite-state | 80 of 81 | 21 of 22 |
| random | 80 of 81 | 21 of 22 |
| edge | 80 of 81 | 21 of 22 |
| kill | 59 of 81 | 12 of 22 |
| audit | 65 of 81 | 6 of 22 |
| review | 53 of 81 | 13 of 22 |
| suite | 80 of 81 | 21 of 22 |
| all seven | 80 of 81 | 21 of 22 |

Branches run: 21 of 22 in the measured modules of the original, 21 of 22 in ported code.
Nothing in the measured modules is declared not ported, so the two figures are the same.
The manifest lists the one branch of ported code that no tape takes
(`coverage.ported.missed`) with a verdict and its reason: unreachable through the adapter.

The one line no tape runs is the last `return word` of `pluralize`, after the loop over
the rules: the last rule matches every word, so the loop always returns first. coverage.py
counts lines and branches of the Python code, not which alternatives inside the regular
expressions were used, which is why the mutation runs below found far more to test than
coverage did. The reports are `shadow/*.coverage.json`.

### Mutation testing

`pgchangeling mutate` changed the port's source one place at a time (`src/lib.rs` and the
adapter; the generated `src/tables.rs` and the tests left out), rebuilt the adapter and
replayed every tape. A mutant is killed when a call that matched now differs.

| | Mutants | Killed | Survived | Unviable | Timed out | Score |
|---|---|---|---|---|---|---|
| Before (no edge tape) | 318 | 153 | 145 | 11 | 9 | 51.3% |
| Edge tape of 7,262 calls | 314 | 248 | 45 | 12 | 9 | 84.6% |
| Edge tape of 7,381 calls | 314 | 254 | 39 | 12 | 9 | 86.7% |
| Edge tape of 7,462 calls | 314 | 255 | 38 | 12 | 9 | 87.0% |
| Edge tape of 7,527 calls, `singularize` fixed | 315 | 256 | 37 | 12 | 10 | 87.4% |

The identifier fix replaced a hand-written check, so the later runs have 4 fewer mutants;
the `singularize` fix adds one.
Every survivor of each run was looked at and classified:

- **Missed, now killed.** Calls the tapes lacked, recorded from the original and added to
  the edge tape: the truthiness of `uppercase_first_letter` and of falsy non-strings in
  `pluralize`; `ordinal` of floats near 9e18 and of the shortest `repr()` forms; `int()`
  of strings with letters, signs and a misplaced `_`; octal escapes, `\g<0>` and
  group names in a separator; four-byte characters, quotes at the end of a word and cased
  characters that are not word characters (such as U+24D0) in `titleize`; a `^` right
  after a negated class's `^`; and `UNCOUNTABLES` patterns with classes, ranges and `$`.
- **Equivalent or unreachable (the 37 left).** 31 cannot change an answer: the starting
  capacity of a string, a buffer that is written over, a mask whose extra bit is set again
  anyway, digits that are already known to be 0 to 7, the order of two rules that no word
  matches both of, `\b` at the first character (where the release build's wrapping index
  reads as no word character), and the like. 3 are in the adapter's answer to a request
  that is not a call of a ported function, 1 changes only the text of an infinite float,
  which JSON cannot carry, and 2 are in `ordinal(i64)`, which the adapter does not call (it
  computes the remainder itself for Python ints of any size); `cargo test` checks that
  function.
- **The timeouts (10)** are mutants that stop a loop from advancing, in the regular
  expression translator, the separator template parser, the `singularize` search or the
  `titleize` scan; they count neither as killed nor as survivors.

`shadow/verification.json` lists every survivor with its reason.

The December 2026 run (`goblin changeling mutate`, both source files, every operator, `-j 4`,
a 10 s call timeout, `--artifact` so a mutant whose release build is byte for byte the
unchanged one is counted as equivalent) started from the 0.2.0 source, which has more
mutants than the runs above:

| | Mutants | Killed | Survived | Unviable | Timed out | Equivalent (same build) | Score |
|---|---|---|---|---|---|---|---|
| 0.2.0, four tapes | 499 | 391 | 73 | 12 | 23 | not measured | 84.3% |
| Kill tape added, adapter calls `ordinal(i64)` | 499 | 413 | 43 | 12 | 24 | 7 | 90.6% |

- **Killed by the kill tape** (`shadow/kill-tape.jsonl`, 9,514 calls): the head search of
  the separator collapse (its failure table), the `n < m`, `p >= free` and end-before-newline
  tests of the separator trim, four-byte separator characters, `\g<0>` separators before a
  final newline, the character just past each block of decimal digits in `ordinal`, and a
  class whose first member is `]` followed by `&&`. The unchanged port matched all of them:
  no port bug was found.
- **`ordinal(i64)` and `ordinalize(i64)`** are now what the adapter calls for an int that
  fits in an i64, so the tapes check the library's own functions; its two survivors of the
  earlier runs are killed.
- **The 24 timeouts** each stop a loop from advancing; each was checked to hang, past 5 s,
  on a recorded call the original answers, so all are counted as detected.
- **The 43 survivors** are each judged equivalent, with the reason in the manifest:
  11 buffers and starting capacities, 9 rule insertions that only swap rules no word
  matches both of, 15 values already fixed by the code around them, 3 adapter answers to
  requests that are not calls, 2 look-behind checks the `regex` crate refuses either way,
  and 3 whose argument is longer (a capital sigma in `titleize`, a run of two multi-byte
  separator characters, the order of the two end checks of the separator trim).

Reviewed score, (killed + timeouts judged detected) / (mutants - unviable - equivalent by
build output - survivors judged equivalent): 437 / 437.

The figures above are for the 0.2.1 source. The 0.2.2 source (new Unicode tables, the
final sigma rule, the digit limit and the scoped flags) was mutated again on 10 December
with every tape (`-j 8` and `-j 10`, a 10 s call timeout, `--artifact`; `src/tables.rs`,
generated, left out). The 39 survivors at moved line numbers were stale, so all were
reviewed again:

| | Mutants | Killed | Survived | Unviable | Timed out | Equivalent (same build) | Score |
|---|---|---|---|---|---|---|---|
| 0.2.2, the five tapes | 549 | 441 | 47 | 14 | 24 | 23 | 90.4% |
| 0.2.2, review tape added | 549 | 445 | 43 | 14 | 24 | 23 | 91.2% |

- **Blind review.** `pgchangeling review` rebuilt each of the 47 survivors without reading
  a reason, sent it 300 generated calls and recorded calls in spellings the replay never
  sends, and ran the unit tests: 45 equivalent, 2 killed by the adapter's tests. Three of
  the 45 were not equivalent all the same, found by reading the code: `camelize(s, False)`
  with a buffer of 3 bytes panics on a first character of 4 (`src/lib.rs:886`), a class
  escape check with its `!` removed refuses `[\n]` in an `UNCOUNTABLES` word
  (`src/lib.rs:176`), and `==` turned to `!=` at `src/lib.rs:162` makes a
  case-insensitive `[\d]` match `i`. The review's probes vary one argument of a recorded
  call, and none of them reached these.
- **The review tape** (`shadow/review-tape.jsonl`, 799 calls) records those calls from the
  original, and ordinalize of ints of 4,299 and 4,300 digits for one of the two the tests
  killed. The unchanged port matched all 799, and the run with it kills the 4 mutants.
- **The 43 left** were reviewed blind again: 42 equivalent and 1 killed by the adapter's
  unit test `the_int_digit_limit` (`src/bin/pgchangeling-adapter.rs:216`, which only an int
  of more than 4,300 digits tells apart, and the recorder cannot write such an int as JSON).
  Every reason in `shadow/verification.json` agrees with the review (`shadow/review.json`).
- **A wider review.** The review's probes now also put probe-library values (a character
  of each UTF-8 length at each place in a text, regular expression syntax and classes) into
  the call's state and into two places at once, and call every function the fresh-input
  spec lists. Run again on the 43 with 5,000 generated calls (seed 0) and the unit tests,
  it gave the same answer: 42 equivalent, 1 killed by the adapter's test, every reason
  agreeing (`shadow/review.json`). `qa/spec.toml` now lists the same 43 survivors with
  the manifest's reasons; it had held 53 from an older run, 49 of them no longer in the
  source, three that run found equivalent by build output, and one whose place now names
  a mutant the tapes kill.
- **The 24 timeouts** each stopped answering for 10 s on a recorded call; they are counted
  as detected, but were not checked one by one on 0.2.2.

Reviewed score, (killed + timeouts counted as detected) / (mutants - unviable - equivalent
by build output - survivors judged equivalent): 469 / 470. A reviewed score says that each
survivor was given a reason that a review could not refute. It did not find the three
defects of 0.2.1 above, which no tape held, and the review itself missed three mutants a
hand-written call kills.

### Faults put in on purpose

Four one-line faults were put into the port, one at a time, and every tape replayed, then
the faults were taken out (`python3 shadow/faults.py`). Calls that differ, beyond the two
expected ones of the plain suite tape:

| Fault | Suite-state (736) | Random (4,000) | Edge (8,903) | Suite (736) |
|---|---|---|---|---|
| `$` no longer matches before a final newline | 0 | 67 | 64 | 0 |
| titlecase from `to_uppercase`, not the titlecase table | 0 | 4 | 2 | 0 |
| under `(?i)`, a class with `i` stops matching U+0130 and U+0131 | 0 | 4 | 29 | 0 |
| `int()` of a string accepts `__` between digits | 0 | 0 | 2 | 0 |

The suite tapes catch none of them.

### Release testing

`qa/spec.toml` describes the twelve functions for the pgchangeling qa engine, which
generates cases for each of 24 testing techniques, records them on inflection 0.5.1
(Python 3.14.7) and replays them on the port; `qa/REPORT.md` has every result and
`pgchangeling qa check` gates on it (`qa/run.sh` runs it all). It found the three
divergences above. The white-box measures on the original cover every line, branch,
condition and def-use pair of the twelve functions that can run, with each one that cannot
given its reason in the spec (the last rule `$` in `PLURALS` matches every string). On the
port, LLVM's coverage while every tape replays through the adapter and `cargo test` runs
(`qa/port_coverage.sh`) is in `qa/white/statement.json`. `cargo clippy --all-targets
--all-features -- -D warnings -W clippy::pedantic` reports nothing; the lints allowed carry
their reasons in the source. The packaged crate (`cargo package`), unpacked and built on
its own, answers every tape and passes its doctest, and `cargo audit` finds no advisory for
its three dependencies (0.2.1; 0.2.2 has two). The library itself needs only regex; serde_json is for the replay adapter alone, which builds only with
the `adapter` feature, as does the speed check.

| Technique | Cases | Result | Measure |
|---|---:|---|---|
| Equivalence partitioning (`ep`) | 358 | pass | cases matching the original: 358 of 358 |
| Boundary values (`bva`) | 125 | pass | cases matching the original: 125 of 125 |
| Decision table (`decision`) | 44 | pass | cases matching the original: 44 of 44 |
| State transitions (`state`) |  | not applicable | No ported function changes any state; the port takes the set as an argument |
| Use cases (`usecase`) | 25 | pass | cases matching the original: 25 of 25 |
| Error guessing (`errorguess`) | 173 | pass | cases matching the original: 173 of 173 |
| Pairwise (`pairwise`) | 141 | pass | value pairs covered by the rows: 72 of 72 |
| Fuzzing (`fuzz`) | 2,400 | pass | cases matching the original: 2,400 of 2,400 |
| Statement coverage (`statement`) | 17,427 | pass | lines of the ported functions run on the original: 41 of 42 |
| Branch coverage (`branch`) | 17,427 | pass | branches of the ported functions taken on the original: 19 of 20 |
| Basis paths (`path`) | 17,427 | pass | basis paths taken (V = cyclomatic complexity per function): 21 of 22 |
| Condition coverage (`condition`) | 17,427 | pass | condition outcomes seen (each atomic condition true and false): 16 of 16 |
| Multiple condition (`mcc`) | 17,427 | pass | condition combinations seen (short-circuit vectors, decisions with at most 4 conditions): 15 of 15 |
| MC/DC (`mcdc`) | 17,427 | pass | conditions shown to independently affect their decision: 8 of 8 |
| Loop testing (`loop`) | 17,427 | pass | loop iteration classes reached (0, 1, 2, many): 9 of 12 |
| Data flow (all-uses) (`dataflow`) | 17,427 | pass | def-use pairs exercised (all-uses: c-uses, and p-uses per branch): 59 of 60 |
| Mutation (`mutation`) | 499 | pass | mutants killed: 405 of 461 |
| Static analysis (`static`) | 1 | pass | open findings (of all findings): 0 of 0 |
| Risk matrix (`matrix`) | 12 | pass | functions at the depth their risk requires: 12 of 12 |
| Targeted regression (`regression`) | 17,427 | pass | calls matching on every tape: 17,427 of 17,427 |
| Defect patterns (`pattern`) | 502 | pass | cases matching the original: 502 of 502 |
| Orthogonal arrays (`oat`) | 18 | pass | cases matching the original: 18 of 18 |
| Installed artifact (`artifact`) | 17,428 | pass | tape calls and examples passing on the installed artifact: 17,428 of 17,428 |
| Security (`security`) | 105 | pass | security checks passed: 4 of 4 |

Verdict: pass (2026-12-04).

### What the tapes do not cover

- The two divergences listed first (`UNCOUNTABLES` words that are not valid patterns, or
  use syntax the `regex` crate lacks).
- Rule lists changed at run time. The tapes record `UNCOUNTABLES` but not `PLURALS` or
  `SINGULARS`, which the port keeps fixed.
- `bytes` arguments, NaN and infinity, which JSON cannot carry.
- Other Python versions. Every Unicode table is Python 3.14.7's (Unicode 16.0); the
  random tape recorded on Python 3.12.3 differs from the one here.
- Other platforms: the tapes were recorded and replayed on one arm64 machine under macOS.
- A clean replay is evidence, not a guarantee: in the 0.2.2 mutation run 43 mutants
  still pass every tape, 42 judged equivalent and 1 killed only by a unit test, each with
  its reason in `shadow/verification.json`; the judgement is a person's reading, checked
  by a blind review.

### Recording a tape

The suite tapes were recorded with the PGchangeling recorder while inflection's tests ran
(the test file from inflection's main branch, commit `88eefaa`, against inflection 0.5.1
from PyPI), for example:

```
PYTHONHASHSEED=155930 python -m pgchangeling --tape shadow/superseded/suite-tape.jsonl \
    --target inflection:camelize ... --target inflection:underscore [--coverage] \
    -- -q test_inflection.py
```

with `--state inflection:UNCOUNTABLES` for the state tape. The others come from
`python shadow/gen_random_tape.py <folder> OUT [--coverage]` and
`python shadow/gen_edge_tape.py <folder> OUT [--coverage]`, where `<folder>` is put first on
the import path (give one without an `inflection` package to use the installed one). They
import the recorder from `pgchangeling` (`pip install "pgchangeling[coverage]"`), or from
`pgoblin.changeling`, the same recorder as PGoblin ships it. `./verify.sh --full` runs all
of this with the exact arguments.

To measure everything again and rewrite the manifest (fields a person wrote are kept):

```sh
cargo build --release --features adapter --bin pgchangeling-adapter
pgchangeling mutate --src src/lib.rs --src src/bin/pgchangeling-adapter.rs \
    --build "cargo build --release --features adapter --bin pgchangeling-adapter" -j 8 --timeout 20 \
    --artifact target/release/pgchangeling-adapter --out mutation.json -- ./target/release/pgchangeling-adapter
pgchangeling manifest write --port inflection --coverage --mutation mutation.json \
    -- ./target/release/pgchangeling-adapter
```

## Speed

100,000 `pluralize` calls over the same ten words, best of five runs, run three times on
one arm64 machine under macOS:

| | Time for 100,000 calls |
|---|---|
| Python 3.12.3, inflection 0.5.1 | 451 to 457 ms |
| Rust 1.99.0, this port (`cargo run --release --features adapter --bin bench`) | 38.5 to 40.0 ms |

The Python figure was taken with the same ten words as `src/bin/bench.rs`:

```sh
python -c 'import timeit, inflection as f; W=["post","octopus","person","sheep","query","matrix","wife","status","CamelOctopus","child"]; print(min(timeit.repeat(lambda: [f.pluralize(W[i % 10]) for i in range(100_000)], number=1, repeat=5)))'
```

## Project layout

```
src/lib.rs                       the port
src/tables.rs                    the Unicode tables, generated from Python 3.14.7
                                 by shadow/gen_unicode_tables.py
src/bin/pgchangeling-adapter.rs  the JSON-lines program the replay talks to
src/bin/bench.rs                 the speed check
tests/inflection.rs              the unit tests
shadow/                          the tapes, their generators, their coverage reports,
                                 verification.json and the fault check (faults.py)
verify.sh                        reproduces verification.json
deprecated/                      the last shapeshift-inflection release, which points here
```

## Contributing

Fixes, new recorded cases and clearer documentation are all welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) has the setup, the checks and the counts a change must
keep. In short: pick an issue (the
[good first issues](https://github.com/Pushkal-Gupta/pgchangeling-inflection/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
are the place to start), comment on it to say you are taking it, write a test that fails
on `main`, fix the port, run `./verify.sh`, and open a pull request that
says `Closes #N`. Never edit a tape to make it match. Everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md).

**AI policy:** AI-assisted contributions are welcome with disclosure in the pull request;
see [AGENTS.md](AGENTS.md).

## Using pgremlin with this repository

pgremlin, the PGoblin bot, reads an issue, writes a test that fails, fixes the code, and
stops with a bundle for you to review. Once you approve it, your own bot opens the pull
request as a draft in your fork, never here. Fork this repository, clone your fork under
`~/Desktop` with an `upstream` remote pointing here, then:

```sh
curl -fsSL https://pgremlin.com/install.sh | sh
goblin init
goblin app-create
goblin learn Pushkal-Gupta/pgchangeling-inflection
goblin fix Pushkal-Gupta/pgchangeling-inflection#N
```

`goblin init` writes `goblin.toml` and finds your clone (pass `--scan <folder>` if it is
not under `~/Desktop`). `goblin app-create` makes your own bot, which can write only to
your forks. `goblin learn` drafts the policy pack that tells PGoblin how to build and test
this repository; read the draft before the first run. pgremlin leaves claimed issues
alone, so claim the issue in a comment first. If you then want the change merged here,
open the pull request yourself and disclose the AI use.

## Security

Please report a vulnerability privately, as [SECURITY.md](SECURITY.md) describes, not in a
public issue.

## Licence

MIT. inflection is distributed under the MIT licence; its notice is kept in
[LICENSE](LICENSE), and this port is distributed under the same terms.

## About pgremlin

pgremlin is the bot of PGoblin, made by Pushkal Gupta. Its PGchangeling records what old
code does and replays it on a port, as this repository shows. Install it and read more at
[pgremlin.com](https://pgremlin.com).

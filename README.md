# inflection-rs

A Rust port of the Python package [inflection](https://github.com/jpvanhal/inflection) 0.5.1,
itself a port of Ruby on Rails' inflector: `camelize`, `dasherize`, `humanize`, `ordinal`,
`ordinalize`, `parameterize`, `pluralize`, `singularize`, `tableize`, `titleize`,
`transliterate` and `underscore`.

The port keeps the Python behaviour that comes from `re` and `str`: `$` also matches before a
final newline, `(?i)` treats U+0130 and U+0131 as forms of `i`, `\w` and `\b` use Python's word
characters, and `titleize` uses titlecase mappings (table in `src/tables.rs`, generated from
Python 3.14 / Unicode 16.0).

The original's `UNCOUNTABLES` is a mutable module global. Here the built-in set is fixed,
and `pluralize_with`, `singularize_with` and `tableize_with` take an `Uncountables` set in its
place, so a caller can reproduce a changed global. The rule lists are still fixed.

`src/bin/shapeshift-adapter.rs` answers JSON-lines calls for shadow replay against the
original. `src/bin/bench.rs` times 100,000 `pluralize` calls.

## Licence

MIT. The original Python code is Copyright (C) 2012-2020 Janne Vanhala; see LICENSE.

## How it was proved

The port was proved with Shapeshifter from [PGoblin](https://pgremlin.com): record calls from
the original's tests, replay them on the port, and compare the answers.

`shadow/suite-tape.jsonl` holds 736 calls recorded from the original's test suite and
`shadow/random-tape.jsonl` 4,000 calls on random inputs (`shadow/gen_random_tape.py`).
`shadow/suite-state-tape.jsonl` holds the same 736 suite calls, each with the value of the
original's `UNCOUNTABLES` as it stood before the call; the adapter uses that set when a call
carries it.

Replayed through `shapeshift-adapter`, all 736 calls of the state tape match, and all 4,000
random calls match. The plain suite tape, which has no state, matches 734 of 736: the two
calls that differ come from a test that adds a word to the original's uncountable list
before calling `singularize`, and without the recorded state the port uses its built-in list.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) has the setup, the replay and the counts a change must
keep, [AGENTS.md](AGENTS.md) the instructions and AI policy for coding agents,
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) the code of conduct, and
[SECURITY.md](SECURITY.md) how to report a vulnerability.

# inflection-rs

A Rust port of the Python package [inflection](https://github.com/jpvanhal/inflection) 0.5.1,
itself a port of Ruby on Rails' inflector: `camelize`, `dasherize`, `humanize`, `ordinal`,
`ordinalize`, `parameterize`, `pluralize`, `singularize`, `tableize`, `titleize`,
`transliterate` and `underscore`.

The port keeps the Python behaviour that comes from `re` and `str`: `$` also matches before a
final newline, `(?i)` treats U+0130 and U+0131 as forms of `i`, `\w` and `\b` use Python's word
characters, and `titleize` uses titlecase mappings (table in `src/tables.rs`, generated from
Python 3.14 / Unicode 16.0).

Not ported: the original's rule lists and `UNCOUNTABLES` are mutable module globals. Here
they are fixed.

`src/bin/shapeshift-adapter.rs` answers JSON-lines calls for shadow replay against the
original. `src/bin/bench.rs` times 100,000 `pluralize` calls.

## Licence

MIT. The original Python code is Copyright (C) 2012-2020 Janne Vanhala; see LICENSE.

## How it was proved

`shadow/suite-tape.jsonl` holds 736 calls recorded from the original's test suite and
`shadow/random-tape.jsonl` 4,000 calls on random inputs (`shadow/gen_random_tape.py`).
Replayed through `shapeshift-adapter`, 734 of 736 and 4,000 of 4,000 match. The two
suite calls that differ come from a test that adds a word to the original's mutable
uncountable list before calling `singularize`; the port keeps that list fixed.

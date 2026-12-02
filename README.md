# shapeshift-inflection

[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)

A Rust port (crate `shapeshift-inflection`) of the Python package
[inflection](https://pypi.org/project/inflection/) 0.5.1: `camelize`, `dasherize`,
`humanize`, `ordinal`, `ordinalize`, `parameterize`, `pluralize`, `singularize`,
`tableize`, `titleize`, `transliterate` and `underscore`. It is proved by replaying 4,736
calls recorded from the Python original. It is a worked example of the Shapeshifter
replay in PGoblin ([pgremlin.com](https://pgremlin.com)): record what the old code really
did, replay it on the new code, fix the biggest group of differences, repeat. The sibling
examples are [shapeshift-humanize-go](https://github.com/Pushkal-Gupta/shapeshift-humanize-go)
(Python to Go) and [shapeshift-semver-ts](https://github.com/Pushkal-Gupta/shapeshift-semver-ts)
(Python to TypeScript).

## Use it

The crate is `shapeshift-inflection`. It is not on crates.io yet; until it is, add it from
the `v0.1.0` tag of this repository:

```sh
cargo add shapeshift-inflection --git https://github.com/Pushkal-Gupta/shapeshift-inflection --tag v0.1.0
```

```rust
use shapeshift_inflection::{camelize, ordinalize, parameterize, pluralize, singularize, underscore};

assert_eq!(pluralize("octopus"), "octopi");
assert_eq!(singularize("people"), "person");
assert_eq!(camelize("device_type", true).unwrap(), "DeviceType");
assert_eq!(underscore("HTMLTidyGenerator"), "html_tidy_generator");
assert_eq!(parameterize("Donald E. Knuth", "-").unwrap(), "donald-e-knuth");
assert_eq!(ordinalize(1003), "1003rd");
```

This example is the crate's doctest, so `cargo test` checks it. Functions that can raise in
Python return `Result<_, PyError>`, where `PyError` names the Python exception type. The
port's page on the Shapeshift site, with its match rate and how to replay the tapes, is
<https://shapeshift.pgremlin.com/ports/inflection>.

## Quick start

To work on the port, you need a stable Rust toolchain with Cargo (edition 2021).

```sh
git clone https://github.com/Pushkal-Gupta/shapeshift-inflection
cd shapeshift-inflection
cargo test
```

`cargo test` runs the unit tests in `src/lib.rs` and `tests/inflection.rs`. The tapes are
replayed with PGoblin, as shown below.

## What was ported

The port keeps the Python behaviour that comes from `re` and `str`: `$` also matches before
a final newline, `(?i)` treats U+0130 and U+0131 as forms of `i`, `\w` and `\b` use
Python's word characters, and `titleize` uses titlecase mappings (the table in
`src/tables.rs`, generated from Python 3.14, Unicode 16.0).

The original's `UNCOUNTABLES` is a mutable module global. Here the built-in set is fixed,
and `pluralize_with`, `singularize_with` and `tableize_with` take an `Uncountables` set in
its place, so a caller can reproduce a changed global. The rule lists are still fixed.

## How the port is proved

A tape is a file of calls recorded from the original Python library while it ran: each
line holds one call with its arguments and either its result or the name of the exception
it raised. Replaying a tape sends every call to the port, through a small adapter program
(`src/bin/shapeshift-adapter.rs`), and compares the answers. A call matches when the port
gives the same result, or raises the same exception type. The tapes are the
specification: when the port and the original disagree, the original's recorded answer is
the right one.

Replayed today:

| Tape | Calls | Where the calls came from | Match |
|---|---|---|---|
| `shadow/suite-state-tape.jsonl` | 736 | the original's test suite, each call with the value of `UNCOUNTABLES` as it stood before the call | 736 of 736 |
| `shadow/random-tape.jsonl` | 4,000 | `shadow/gen_random_tape.py`, seed 7: random words and strings, including non-ASCII letters, newlines and wrong argument types; 268 of them end in an exception in the original | 4,000 of 4,000 |
| `shadow/suite-tape.jsonl` | 736 | the same suite calls without the recorded state | 734 of 736 |

The two calls of the plain suite tape that differ are expected: they come from a test that
adds a word to the original's uncountable list before calling `singularize`, and without
the recorded state the port uses its built-in list. The state tape holds the same calls
with the list, and the adapter uses that set when a call carries it.

To rerun the replay, install PGoblin, build the adapter and replay each tape from the
repository root:

```sh
curl -fsSL https://pgremlin.com/install.sh | sh
cargo build --release --bin shapeshift-adapter
goblin shapeshift replay shadow/suite-state-tape.jsonl -- ./target/release/shapeshift-adapter
goblin shapeshift replay shadow/random-tape.jsonl -- ./target/release/shapeshift-adapter
goblin shapeshift replay shadow/suite-tape.jsonl -- ./target/release/shapeshift-adapter
```

Add `--out report.json` for the full list of calls that differ. The adapter reads one JSON
request per line, `{"fn", "args", "kwargs"}`, and answers one line: `{"result": ...}`,
`{"error": "<Python exception type>"}`, or `{"unsupported": true}`. To record the random
tape again, run `python shadow/gen_random_tape.py <inflection source folder> <out.jsonl>`.

A clean replay is evidence, not a guarantee: it shows the port answers these calls as the
original did, not every possible call.

## Speed

100,000 `pluralize` calls over the same ten words, best of five runs, run three times on
one arm64 machine under macOS:

| | Time for 100,000 calls |
|---|---|
| Python 3.12.3, inflection 0.5.1 | 451 to 457 ms |
| Rust 1.99.0, this port (`cargo run --release --bin bench`) | 38.5 to 40.0 ms |

The Python figure was taken with the same ten words as `src/bin/bench.rs`:

```sh
python -c 'import timeit, inflection as f; W=["post","octopus","person","sheep","query","matrix","wife","status","CamelOctopus","child"]; print(min(timeit.repeat(lambda: [f.pluralize(W[i % 10]) for i in range(100_000)], number=1, repeat=5)))'
```

## Project layout

```
src/lib.rs                       the port
src/tables.rs                    the titlecase table, generated from Python
src/bin/shapeshift-adapter.rs    the JSON-lines program the replay talks to
src/bin/bench.rs                 the speed check
tests/inflection.rs              the unit tests
shadow/                          the recorded tapes and gen_random_tape.py
```

## Contributing

Fixes, new recorded cases and clearer documentation are all welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) has the setup, the checks and the counts a change must
keep. In short: pick an issue (the
[good first issues](https://github.com/Pushkal-Gupta/shapeshift-inflection/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
are the place to start), comment on it to say you are taking it, write a test that fails
on `main`, fix the port, run `cargo test` and every replay, and open a pull request that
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
goblin learn Pushkal-Gupta/shapeshift-inflection
goblin fix Pushkal-Gupta/shapeshift-inflection#N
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

pgremlin is the bot of PGoblin, made by Pushkal Gupta. Its Shapeshifter records what old
code does and replays it on a port, as this repository shows. Install it and read more at
[pgremlin.com](https://pgremlin.com).

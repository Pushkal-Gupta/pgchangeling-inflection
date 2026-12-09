# AGENTS.md

Instructions for AI coding agents working in this repository, and for the people who run
them.

## The project

This is a Rust port of the Python package inflection 0.5.1. The port is proved by
replaying calls recorded from the original: the tapes in `shadow/` are the specification.
`src/lib.rs` holds the port, `src/tables.rs` the titlecase table generated from Python,
`src/bin/pgchangeling-adapter.rs` the JSON-lines program the replay talks to,
`src/bin/bench.rs` the speed check, `tests/inflection.rs` the unit tests and `shadow/` the
recorded tapes with their generators (`gen_random_tape.py`, `gen_edge_tape.py`), their
coverage reports, `verification.json` and the fault check `faults.py`.

## Commands

```sh
cargo test
cargo clippy --all-targets --all-features
```

Clippy reports no warnings today; keep it that way. The existing code is not
formatted with rustfmt, so do not run `cargo fmt` over the whole tree; keep the
surrounding style instead. `cargo test` runs the unit tests in `src/lib.rs` and
`tests/inflection.rs`; the tapes are replayed with PGchangeling
(`pip install pgchangeling`), as below.

Replay every tape before you call a change finished (needs PGchangeling:
`pip install pgchangeling`), or run `./verify.sh`, which does it and checks the hashes:

```sh
cargo build --release --features adapter --bin pgchangeling-adapter
pgchangeling replay shadow/suite-state-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/random-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/edge-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/kill-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/superseded/suite-tape.jsonl -- ./target/release/pgchangeling-adapter
```

## What a change must keep

| Tape | Calls that must match |
|---|---|
| `shadow/suite-state-tape.jsonl` | 736 of 736 |
| `shadow/random-tape.jsonl` | 4,000 of 4,000 |
| `shadow/edge-tape.jsonl` | 8,903 of 8,903 |
| `shadow/kill-tape.jsonl` | 9,514 of 9,514 |
| `shadow/superseded/suite-tape.jsonl` | 734 of 736 |

The two calls of `shadow/superseded/suite-tape.jsonl` that differ are expected: they come from a test
that adds a word to the original's uncountable list, and that tape does not record the
list. `shadow/suite-state-tape.jsonl` holds the same calls with the list and matches in
full. A change must keep all four counts, and must not raise the plain suite tape to 736
by special-casing those two calls.

## Conventions

- Work on one claimed issue at a time. Read the issue's comments first: if someone has
  claimed it or a pull request for it is open, stop and pick another.
- Match the original Python library, not what seems sensible: when the two disagree, the
  original's recorded answer is the right one.
- Write a test that fails on `main` before you change the port.
- Keep the dependencies in `Cargo.toml` as they are unless the change needs another one,
  and say why in the pull request.
- Make the smallest change that fixes the issue. No unrelated refactors or reformatting.
- The pull request description says `Closes #N`, pastes the replay summaries and fills in
  the template's checklist.
- Commit messages have a short subject in the imperative. Put AI disclosure in the pull
  request description, not in commit trailers.

## What to leave alone

- The recorded tapes in `shadow/`. Never edit, trim or re-record one to make the port
  pass.
- `src/tables.rs`: the titlecase table, generated from Python 3.14 (Unicode 16.0). Change
  it only by regenerating it, and say how in the pull request.
- `LICENSE`, which keeps the original library's notice.

## AI policy

AI-assisted contributions are welcome here. Disclose AI use in the pull request
description: say which tool helped and what you checked yourself. The person who opens the
pull request is responsible for all of it, must understand the change, and must have run
the tests and every replay locally before opening it.

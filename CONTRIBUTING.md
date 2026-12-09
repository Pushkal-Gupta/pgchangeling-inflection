# Contributing

This repository is a Rust port of the Python package inflection 0.5.1, proved by replaying
calls recorded from the original. It is a worked example of the PGchangeling replay in
[PGoblin](https://pgremlin.com).
Fixes, new recorded cases and clearer documentation are all welcome.

## Set up

You need a stable Rust toolchain with Cargo (edition 2021).

```sh
git clone https://github.com/<you>/pgchangeling-inflection
cd pgchangeling-inflection
```

## Run the tests and linters

```sh
cargo test
cargo clippy --all-targets --all-features
```

Clippy reports no warnings today; keep it that way. The existing code is not
formatted with rustfmt, so do not run `cargo fmt` over the whole tree; keep the
surrounding style instead. `cargo test` runs the unit tests in `src/lib.rs` and
`tests/inflection.rs`; the tapes are replayed with PGchangeling
(`pip install pgchangeling`), as below.

## Replay the recorded calls

Each line of a tape in `shadow/` is one call to the original Python library with its
arguments and its result, or the name of the exception it raised. To replay them on the
port, install PGchangeling (`pip install pgchangeling`) and run, from the repository
root:

```sh
cargo build --release --features adapter --bin pgchangeling-adapter
pgchangeling replay shadow/suite-state-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/random-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/edge-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/kill-tape.jsonl -- ./target/release/pgchangeling-adapter
pgchangeling replay shadow/superseded/suite-tape.jsonl -- ./target/release/pgchangeling-adapter
```

Add `--out report.json` for the full list of calls that differ.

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
by special-casing those two calls. A pull request that lowers a count is not ready, even
if its own tests pass. Never edit a tape to make it match: the tapes are the record of
what the original did. A new case belongs on a new tape recorded from the original (see
the README), not typed by hand.

## How to work on an issue

1. Pick an issue (the
   [good first issues](https://github.com/Pushkal-Gupta/pgchangeling-inflection/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
   are the place to start) and comment on it to say you are taking it. If someone has
   already claimed it, or a pull request for it is open, pick another one. For anything
   larger than a small fix, open an issue first so the approach can be agreed.
2. Make a branch from an up-to-date `main`, for example `git switch -c fix-42` for
   issue 42.
3. Write the test first: a unit test that fails on `main`, or a call the replay shows
   differing. Watch it fail.
4. Fix the port, then run the tests, the linters and every replay above.
5. Open a pull request against `main` here. Put `Closes #N` in the description, paste the
   replay summaries, and fill in the checklist.

Keep each pull request to one issue: no unrelated renames, reformatting or extra fixes.

## Commit email

GitHub credits a commit to you only when its email belongs to your account. If you do not
want to publish your own address, use the noreply address shown at
<https://github.com/settings/emails>:

```sh
git config user.email "<id>+<username>@users.noreply.github.com"
```

## Trying pgremlin here

pgremlin is the bot of [PGoblin](https://pgremlin.com). It reads an issue, writes a test
that fails, fixes the code, and opens a draft pull request in your own fork, never here.

```sh
curl -fsSL https://pgremlin.com/install.sh | sh
goblin init
goblin app-create
goblin learn Pushkal-Gupta/pgchangeling-inflection
goblin fix Pushkal-Gupta/pgchangeling-inflection#N
```

Run these with your fork cloned under `~/Desktop` and an `upstream` remote pointing here;
`goblin init` finds the clone there (pass `--scan <folder>` if it is elsewhere).
`goblin app-create` makes your own bot, which can write only to your forks, and
`goblin learn` drafts the policy pack that tells PGoblin how to build and test this
repository; read the draft before the first run. pgremlin leaves claimed issues alone, so
claim the issue in a comment first, as a person would. If you then want the change merged
here, open the pull request yourself and disclose the AI use.

## AI use and conduct

AI-assisted contributions are welcome; [AGENTS.md](AGENTS.md) has the policy. Everyone
taking part follows the [code of conduct](CODE_OF_CONDUCT.md). Report security problems
as [SECURITY.md](SECURITY.md) describes.

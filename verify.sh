#!/bin/sh
# Reproduce the proof in shadow/verification.json.
#
#   ./verify.sh          cargo test (the adapter's own tests too), build the adapter, replay every tape with pgchangeling
#                        and check each tape's SHA-256, calls and matched calls against
#                        shadow/verification.json (`pgchangeling manifest check`)
#   ./verify.sh --full   also record the tapes again from inflection 0.5.1 on Python 3.14.7
#                        in a fresh environment, require them to be identical byte for
#                        byte, print inflection's branch coverage while each ran, and
#                        require src/tables.rs to be what that Python generates
#
# Needs cargo and pgchangeling (`pip install pgchangeling`; set PGCHANGELING to another
# command, such as "uvx pgchangeling"). --full also needs uv, git and network access; it
# installs the recorder named by PGCHANGELING_SPEC (default: pgchangeling 0.2.0 from PyPI;
# a local checkout of the harness works too, as a path).
set -eu
cd "$(dirname "$0")"
here=$(pwd)
pgchangeling=${PGCHANGELING:-pgchangeling}

cargo test --release --features adapter
cargo build --release --features adapter --bin pgchangeling-adapter
# shadow/superseded/suite-tape.jsonl holds the suite calls without the global they read;
# two of its calls differ by design (README, "Tapes"), so its replay is printed, not gated.
# shadow/ledger.jsonl is the release gate's ledger, not a tape.
for tape in shadow/*.jsonl shadow/superseded/*.jsonl; do
    [ "$tape" = shadow/ledger.jsonl ] && continue
    $pgchangeling replay "$tape" -- ./target/release/pgchangeling-adapter | head -1 |
        sed "s#^#$tape: #"
done
$pgchangeling manifest check -- ./target/release/pgchangeling-adapter

[ "${1:-}" = "--full" ] || exit 0

recorder="${PGCHANGELING_SPEC:-pgchangeling==0.2.0}"
work="${TMPDIR:-/tmp}/pgchangeling-inflection-verify"
rm -rf "$work"
mkdir -p "$work/tapes"
uv venv -q --python 3.14.7 "$work/venv"
py="$work/venv/bin/python"
uv pip install -q --python "$py" inflection==0.5.1 pytest==9.2.0 coverage==7.18.0 "$recorder"
# The suite tapes ran the tests of inflection's main branch (commit 88eefaa, the 0.5.1
# tests with type hints) against inflection 0.5.1 as installed from PyPI. The test file
# runs alone in a folder, so the installed inflection is the one imported.
git clone -q https://github.com/jpvanhal/inflection "$work/inflection"
git -C "$work/inflection" -c advice.detachedHead=false checkout -q 88eefaacf7d0caaa701af7c8ab2d0ab3f17086f1
mkdir -p "$work/tests"
cp "$work/inflection/test_inflection.py" "$work/tests/"

targets=""
for f in camelize dasherize humanize ordinal ordinalize parameterize pluralize singularize \
         tableize titleize transliterate underscore; do
    targets="$targets --target inflection:$f"
done
# The tests walk the UNCOUNTABLES set, whose order follows the string hash seed. With
# seed 155930 and no bytecode cache, the plain suite tape comes back in its recorded
# order. The seed of the state tape was not kept: eight of its calls come back in another
# order, so that tape is compared line by line, sorted.
export PYTHONDONTWRITEBYTECODE=1
(cd "$work/tests" &&
    PYTHONHASHSEED=155930 "$py" -m pgchangeling --tape "$work/tapes/suite-tape.jsonl" \
        $targets --coverage -- -q -p no:cacheprovider test_inflection.py > /dev/null &&
    PYTHONHASHSEED=155930 "$py" -m pgchangeling --tape "$work/tapes/suite-state-tape.jsonl" \
        $targets --state inflection:UNCOUNTABLES --coverage -- \
        -q -p no:cacheprovider test_inflection.py > /dev/null)
"$py" shadow/gen_random_tape.py "$work/tests" "$work/tapes/random-tape.jsonl" --coverage
"$py" shadow/gen_edge_tape.py "$work/tests" "$work/tapes/edge-tape.jsonl" --coverage
"$py" shadow/gen_kill_tape.py "$work/tests" "$work/tapes/kill-tape.jsonl" --coverage
"$py" shadow/gen_audit_tape.py "$work/tests" "$work/tapes/audit-tape.jsonl" --coverage
"$py" shadow/gen_review_tape.py "$work/tests" "$work/tapes/review-tape.jsonl" --coverage
# Every Unicode table the port reads comes from this Python, code point by code point.
"$py" shadow/gen_unicode_tables.py --check

# The plain suite tape was recorded before the recorder wrote "state": null on calls
# without state; that field is dropped before comparing it.
sed 's/,"state":null}$/}/' "$work/tapes/suite-tape.jsonl" > "$work/tapes/suite-tape.cmp"
mv "$work/tapes/suite-tape.cmp" "$work/tapes/suite-tape.jsonl"
for tape in shadow/*.jsonl shadow/superseded/*.jsonl; do
    [ "$tape" = shadow/ledger.jsonl ] && continue
    name=$(basename "$tape")
    if cmp -s "$work/tapes/$name" "$tape"; then
        echo "$name: re-recorded tape is identical"
    elif [ "$name" = suite-state-tape.jsonl ] &&
            [ "$(sort "$work/tapes/$name" | shasum)" = "$(sort "$tape" | shasum)" ]; then
        echo "$name: re-recorded tape has the same lines in another order"
    else
        echo "$name: re-recorded tape DIFFERS"
        exit 1
    fi
done
for report in "$work"/tapes/*.coverage.json; do
    "$py" -c 'import json, sys; r = json.load(open(sys.argv[1])); print(sys.argv[1].rsplit("/", 1)[1] + ": lines", r["lines"][0], "of", r["lines"][1], "branches", r["branches"][0], "of", r["branches"][1])' "$report"
done

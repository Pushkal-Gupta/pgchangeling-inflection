#!/bin/sh
# Run every release-testing technique for the crate and write qa/report.json and
# qa/REPORT.md, with the pgchangeling qa engine (PGCHANGELING: its checkout, default the one
# next to this repository), then gate on them.
#
#   qa/run.sh
#
# The original is inflection 0.5.1 from PyPI, installed into qa/work/orig; everything runs
# on Python 3.14.7, the version the shadow/ tapes were recorded on (the titlecase table and
# Python's word characters follow its Unicode 16.0). The dependency audit needs cargo-audit
# (`cargo install cargo-audit --locked`, or run once with --install-tools).
set -eu
cd "$(dirname "$0")/.."
harness="${PGCHANGELING:-$PWD/../pgchangeling}"
run() { uv run -q --no-project --python 3.14.7 --with-editable "$harness" --with coverage==7.18.0 "$@"; }
[ -d qa/work/orig/inflection ] || {
    uv pip install -q --python 3.14.7 --target qa/work/orig inflection==0.5.1
    # The wheel also carries an older inflection.py beside the package; the package wins on
    # import, and removing the file makes that plain.
    rm -f qa/work/orig/inflection.py
}
cargo build --release --quiet --features adapter --bin pgchangeling-adapter
run pgchangeling qa run -j 4
run pgchangeling qa check

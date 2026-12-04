#!/bin/sh
# The port's line and branch coverage, as LCOV, while every tape (shadow/*.jsonl and
# shadow/qa/*.jsonl) replays through the adapter and `cargo test` runs the unit tests.
# The white-box runner of `pgchangeling qa` reads it ([white] port_coverage_cmd).
#
#   qa/port_coverage.sh OUT.lcov
#
# Rust's branch coverage is behind -Z coverage-options=branch, an unstable option; this
# turns it on for this build with RUSTC_BOOTSTRAP=1 instead of a nightly toolchain. It
# needs llvm-profdata and llvm-cov of the LLVM version rustc uses (rustup's llvm-tools, or
# Homebrew's llvm, found below), and python3.
set -eu
cd "$(dirname "$0")/.."
out=$1
llvm=""
for d in "${LLVM_BIN:-}" /opt/homebrew/opt/llvm/bin /usr/local/opt/llvm/bin; do
    if [ -n "$d" ] && [ -x "$d/llvm-cov" ]; then llvm=$d; break; fi
done
[ -n "$llvm" ] || { echo "llvm-cov not found; set LLVM_BIN" >&2; exit 1; }
work=qa/work/cov
rm -rf "$work"
mkdir -p "$work"
export RUSTC_BOOTSTRAP=1 RUSTFLAGS="-C instrument-coverage -Z coverage-options=branch" \
    CARGO_TARGET_DIR="$work/target" LLVM_PROFILE_FILE="$PWD/$work/p-%p-%m.profraw"
cargo test --release --quiet --features adapter >/dev/null 2>&1
cargo build --release --quiet --features adapter --bin pgchangeling-adapter
# Each tape's requests go to the adapter on stdin, which then ends, so the adapter exits
# on its own and writes its profile (a replay that kills the adapter at the end would
# leave none). Which answers match is judged elsewhere (regression, artifact).
for tape in shadow/*.jsonl shadow/qa/*.jsonl; do
    python3 -c 'import json, sys
for line in open(sys.argv[1], encoding="utf-8"):
    if line.strip():
        c = json.loads(line)
        r = {"fn": c["fn"], "args": c.get("args", []), "kwargs": c.get("kwargs", {})}
        if c.get("state") is not None:
            r["state"] = c["state"]
        print(json.dumps(r))' "$tape" | "$work/target/release/pgchangeling-adapter" >/dev/null
done
"$llvm/llvm-profdata" merge -sparse "$work"/*.profraw -o "$work/all.profdata"
objects=""
for b in $(ls "$work"/target/release/deps/pgchangeling_inflection-* \
              "$work"/target/release/deps/inflection-* \
              "$work"/target/release/pgchangeling-adapter |
           grep -v '\.d$' | grep -v '\.rlib$' | grep -v '\.rmeta$'); do
    objects="$objects -object $b"
done
# shellcheck disable=SC2086
"$llvm/llvm-cov" export -format=lcov -instr-profile="$work/all.profdata" $objects \
    --ignore-filename-regex='(/rustc/|/library/|/tests/|\.cargo/|src/bin/bench\.rs)' > "$out"
"$llvm/llvm-cov" --version | head -2 | tail -1 >&2

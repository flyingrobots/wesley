#!/usr/bin/env bash
# Control for the bench probe: unpack the stand-in's .crate (left by the gate's
# `cargo package` in fixtures/bench/target/package) at the same mirrored depth
# the gate uses, then build its benches, as a consumer running `cargo bench`
# would. Expect a `couldn't read` failure.
set -u
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty
dest="$base/fixtures/unpack-bench/workspace/crates"
test ! -e "$base/fixtures/unpack-bench" || { echo "exists"; exit 98; }
mkdir -p "$dest"
tar -xzf "$base/fixtures/bench/target/package/wesley-cli-canon-0.0.0.crate" -C "$dest"
cd "$dest/wesley-cli-canon-0.0.0" || exit 99
out="$base/evidence/bench-from-archive.log"
CARGO_TARGET_DIR="$base/fixtures/unpack-bench/target" cargo bench --no-run --locked --offline >"$out" 2>&1
code=$?
echo "exit=$code" >>"$out"
echo "exit=$code log=$out"

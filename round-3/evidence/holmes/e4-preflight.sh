#!/bin/bash
# E4: one full cargo xtask preflight at the head in Holmes's tree, timed.
# Writes only under the Holmes write directory (target dir and evidence).
cd ~/.local/state/baker-street/cases/wesley-pr1130-r6/tree-holmes || exit 2
OUT=round-3/evidence/holmes/e4
mkdir -p "$OUT"
git rev-parse HEAD > "$OUT/head.txt"
git status --porcelain > "$OUT/git-status-before.txt"
cargo --version > "$OUT/toolchain.txt"
rustc --version >> "$OUT/toolchain.txt"
node --version >> "$OUT/toolchain.txt" 2>&1
# A fresh target dir: holmes/target holds an xtask binary built from mutant m1,
# which Cargo reused as fresh for run m2 (see HOLMES.md, probe erratum).
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r6/holmes/target-e4
/usr/bin/time -p cargo xtask preflight > "$OUT/preflight.stdout" 2> "$OUT/preflight.stderr"
echo "exit=$?" > "$OUT/result.txt"
git status --porcelain > "$OUT/git-status-after.txt"

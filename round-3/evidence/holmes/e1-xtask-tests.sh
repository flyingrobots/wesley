#!/bin/bash
# E1: run the xtask unit and integration tests at the head in Holmes's tree.
# Writes only under the Holmes write directory.
cd ~/.local/state/baker-street/cases/wesley-pr1130-r6/tree-holmes || exit 2
OUT=round-3/evidence/holmes/e1
mkdir -p "$OUT"
git rev-parse HEAD > "$OUT/head.txt"
git status --porcelain > "$OUT/git-status.txt"
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r6/holmes/target
/usr/bin/time -p cargo test -p xtask --locked --offline > "$OUT/test.stdout" 2> "$OUT/test.stderr"
echo "exit=$?" > "$OUT/result.txt"

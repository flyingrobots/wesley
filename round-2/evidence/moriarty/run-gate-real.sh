#!/usr/bin/env bash
# Run `cargo xtask packaged-tests` (the alias expands to
# `cargo run --package xtask -- packaged-tests`) in Moriarty's tree on the real
# crate, with Moriarty's target directory and a dedicated, initially empty
# TMPDIR so leftover scratch can be seen afterwards.
# Argument 1: transcript label (also names the TMPDIR under moriarty/tmp/).
set -u
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty
tmp="$base/tmp/$1"
test ! -e "$tmp" || { echo "tmp exists"; exit 98; }
mkdir -p "$tmp"
export CARGO_TARGET_DIR="$base/target"
unset CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
export TMPDIR="$tmp"
cd "$base/../tree-moriarty" || exit 99
out="$base/evidence/gate-real-$1.log"
start=$(date +%s)
cargo xtask packaged-tests >"$out" 2>&1
code=$?
end=$(date +%s)
{
  echo "exit=$code elapsed=$((end-start))s"
  echo "TMPDIR contents after run:"
  command ls -A "$tmp"
} >>"$out"
echo "exit=$code elapsed=$((end-start))s log=$out leftover=$(command ls -A "$tmp" | wc -l)"

#!/usr/bin/env bash
# Run the current xtask binary's `packaged-tests` in a stand-in workspace with
# TMPDIR set to a directory inside that workspace.
# Argument 1: fixture directory name under moriarty/fixtures.
# Argument 2: transcript label.
set -u
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty
xtask="$base/target/debug/xtask"
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
mkdir -p "$base/fixtures/$1/inner-tmp"
export TMPDIR="$base/fixtures/$1/inner-tmp"
cd "$base/fixtures/$1" || exit 99
out="$base/evidence/gate-standin-$2.log"
"$xtask" packaged-tests >"$out" 2>&1
code=$?
{
  echo "exit=$code"
  echo "inner-tmp contents after run:"
  command ls -A "$TMPDIR"
} >>"$out"
echo "exit=$code log=$out"

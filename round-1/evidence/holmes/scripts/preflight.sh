#!/usr/bin/env bash
# Holmes probe: `cargo xtask preflight` at the sealed head, from the
# repository's own files (AGENTS.md "Before you finish", docs/ci.md).
# Oracle: the command's exit status. Compiling/Downloading lines are dropped
# from the saved output; nothing else is removed.
set -euo pipefail

case_dir="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$case_dir" || exit 1
[ -f "$case_dir/header-input.json" ] || { echo "SETUP: not the case directory"; exit 2; }
tree="$case_dir/tree-holmes"
head=368222116b7b24a063089b1fa5df9f7753a4cd73
actual="$(git -C "$tree" rev-parse HEAD)"
[ "$actual" = "$head" ] || { echo "SETUP: tree-holmes at $actual"; exit 2; }

echo "## cargo xtask preflight   (cwd: tree-holmes, revision $actual)"
start=$(date +%s)
set +e
(cd "$tree" && CARGO_TARGET_DIR="$case_dir/scratch/holmes/target-preflight" cargo xtask preflight 2>&1) \
  | grep -v -E '^\s*(Compiling|Downloaded|Downloading)'
status=${PIPESTATUS[0]}
set -e
echo "exit=$status"
echo "elapsed_seconds=$(( $(date +%s) - start ))"
echo "## working tree after the run (must print nothing):"
git -C "$tree" status --porcelain

#!/usr/bin/env bash
# Usage: probe_merge_1114.sh <case-dir> <owner-checkout>. Trial merge (never committed) of the
# draft PR #1114 head into the sealed head in a throwaway detached worktree, then the checks
# that PR adds for wesley-cli-canon and the acceptance command on the merged tree.
set -uo pipefail
CASE="${1:?case dir}"; REPO="${2:?repo}"
WT="$CASE/tree-moriarty-merge1114"
[ -e "$WT" ] && { echo "refusing: worktree exists"; exit 1; }
git -C "$REPO" worktree add --detach "$WT" 368222116b7b24a063089b1fa5df9f7753a4cd73 >/dev/null 2>&1 || exit 1
cd "$WT" || exit 1
[ "$(git rev-parse HEAD)" = 368222116b7b24a063089b1fa5df9f7753a4cd73 ] || exit 1
git symbolic-ref -q HEAD && { echo "not detached"; exit 1; }
export CARGO_TERM_COLOR=never
export CARGO_TARGET_DIR="$CASE/scratch/moriarty/target-merge1114"
run() { echo "## \$ $*"; "$@" 2>&1 | grep -v -E '^\s+(Compiling|Downloaded|Downloading|Checking|Locking|Updating|Blocking) ' ; echo "## exit=${PIPESTATUS[0]}"; }
run git merge --no-commit --no-ff 16c26867a032aa818b51ebda9988d26258ad2c03
run git status --short
run git diff --cached -- crates/wesley-cli-canon/Cargo.toml
run cargo test -p xtask --locked release_crates
run cargo xtask docs-check
run cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty
run cargo package --offline --allow-dirty --list -p wesley-cli-canon
OUT="$CASE/scratch/moriarty/merge1114-unpack"
[ -e "$OUT" ] && { echo "refusing: unpack exists"; exit 1; }
mkdir -p "$OUT"
tar -xzf "$CARGO_TARGET_DIR"/package/wesley-cli-canon-*.crate -C "$OUT"
cd "$OUT"/wesley-cli-canon-* || exit 1
export CARGO_TARGET_DIR="$OUT/target"
run cargo test --locked --offline

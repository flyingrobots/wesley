#!/usr/bin/env bash
# Usage: probe_workspace_lists.sh <case-dir>. Lists and runs the wesley-cli-canon tests in the
# workspace at the base and at the head, each with its own target directory.
set -uo pipefail
CASE="${1:?case dir}"
export CARGO_TERM_COLOR=never
for pair in "tree-moriarty-base:base" "tree-moriarty:head"; do
  TREE="${pair%%:*}"; LABEL="${pair##*:}"
  cd "$CASE/$TREE" || exit 1
  export CARGO_TARGET_DIR="$CASE/scratch/moriarty/target-ws-$LABEL"
  echo "## $LABEL $(git rev-parse HEAD)"
  echo "## \$ cargo test -p wesley-cli-canon --locked -- --list"
  cargo test -p wesley-cli-canon --locked -- --list 2>/dev/null | grep -E ': test$|- \(line' | sort > "$CASE/scratch/moriarty/list-$LABEL.txt"
  echo "## exit=${PIPESTATUS[0]} names=$(wc -l < "$CASE/scratch/moriarty/list-$LABEL.txt" | tr -d ' ')"
  echo "## \$ cargo test -p wesley-cli-canon --locked"
  cargo test -p wesley-cli-canon --locked 2>&1 | grep -E '^(test result|     Running|   Doc-tests|error)'
  echo "## exit=${PIPESTATUS[0]}"
  echo "## dirty=$(git status --porcelain | wc -l | tr -d ' ')"
done
echo "## diff of sorted test names, base vs head (empty means identical)"
diff "$CASE/scratch/moriarty/list-base.txt" "$CASE/scratch/moriarty/list-head.txt"; echo "## diff exit=$?"
cat "$CASE/scratch/moriarty/list-head.txt"

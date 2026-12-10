#!/usr/bin/env bash
# Runs one deliberate fault in its own detached worktree. Arguments: candidate
# worktree, mutants parent directory, output directory, shared cargo target
# directory, fault name, repository-relative file, perl program.
# The repair under test is read from <output>/repair-under-test.patch, which
# run-mutants.sh wrote; the worktree starts from the candidate's HEAD.
set -euo pipefail

SUBJECT="$1"
MUTANTS="$2"
OUT="$3"
TARGET="$4"
NAME="$5"
FILE="$6"
PROGRAM="$7"

cd "$SUBJECT" || exit 1
[ "$(git rev-parse --show-toplevel)" = "$SUBJECT" ] || exit 1
BASE="$(git rev-parse HEAD)"
TREE="$MUTANTS/wt-1104-mutant-$NAME"
git worktree add --detach "$TREE" "$BASE" > /dev/null 2>&1
cd "$TREE" || exit 1
[ "$(git rev-parse --show-toplevel)" = "$TREE" ] || exit 1
git apply "$OUT/repair-under-test.patch"
git diff > "$OUT/$NAME.before.patch"
perl -0pi -e "$PROGRAM" "$FILE"
git diff > "$OUT/$NAME.after.patch"
if cmp -s "$OUT/$NAME.before.patch" "$OUT/$NAME.after.patch"; then
  echo "$NAME: the fault did not apply" | tee "$OUT/$NAME.out"
  exit 0
fi
set +e
CARGO_TARGET_DIR="$TARGET" cargo test --locked --no-fail-fast -p wesley-core \
  --test normalized_schema_roots --test normalized_schema_description \
  --test generated_contracts > "$OUT/$NAME.out" 2>&1
echo "exit=$?" >> "$OUT/$NAME.out"
set -e
echo "== $NAME"
grep -E "^test .*FAILED|^test result|could not compile|^error(\[|:)" "$OUT/$NAME.out" || true

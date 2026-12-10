#!/usr/bin/env bash
# Calibrates the four repair tests that passed on the red commits, each against
# one deliberate fault. Every fault runs in its own detached worktree made from
# the red commit plus the uncommitted repair; the candidate worktree is not
# touched. Arguments: candidate worktree, mutants parent directory, output
# directory, shared cargo target directory.
set -euo pipefail

SUBJECT="$1"
MUTANTS="$2"
OUT="$3"
TARGET="$4"

cd "$SUBJECT" || exit 1
[ "$(git rev-parse --show-toplevel)" = "$SUBJECT" ] || exit 1
BASE="$(git rev-parse HEAD)"
git diff > "$OUT/repair-under-test.patch"

run_mutant() {
  local name="$1" file="$2" program="$3" filter="$4"
  local tree="$MUTANTS/wt-1104-mutant-$name"
  git -C "$SUBJECT" worktree add --detach "$tree" "$BASE" > /dev/null 2>&1
  cd "$tree" || exit 1
  [ "$(git rev-parse --show-toplevel)" = "$tree" ] || exit 1
  git apply "$OUT/repair-under-test.patch"
  git diff > "$OUT/$name.before.patch"
  perl -0pi -e "$program" "$file"
  git diff > "$OUT/$name.after.patch"
  if cmp -s "$OUT/$name.before.patch" "$OUT/$name.after.patch"; then
    echo "$name: the fault did not apply" | tee "$OUT/$name.out"
    return
  fi
  set +e
  CARGO_TARGET_DIR="$TARGET" cargo test --locked --no-fail-fast -p wesley-core \
    --test normalized_schema_roots --test normalized_schema_description \
    --test generated_contracts -- $filter > "$OUT/$name.out" 2>&1
  echo "exit=$?" >> "$OUT/$name.out"
  set -e
  echo "== $name"
  grep -E "^test .*FAILED|^test result|could not compile|^error(\[|:)" "$OUT/$name.out" || true
}

run_mutant description-keeps-source-spelling \
  crates/wesley-core/src/adapters/apollo/schema_roots.rs \
  's/let description = definition\.and_then\(\|schema\| description_from\(schema\.description\(\)\)\);/let description = definition.and_then(|schema| schema.description()).map(|node| apollo_parser::cst::CstNode::source_string(&node));/' \
  ""

run_mutant description-always-quoted \
  crates/wesley-core/src/domain/normalized_schema_definition.rs \
  's/if block_string_holds\(text\) \{/if block_string_holds(text) && text.is_empty() {/' \
  ""

run_mutant quoted-description-drops-carriage-return \
  crates/wesley-core/src/domain/normalized_schema_definition.rs \
  's/serde_json::Value::from\(text\)\.to_string\(\)/serde_json::Value::from(text.replace(\x27\\r\x27, "\\n")).to_string()/' \
  ""

run_mutant mutation-root-not-written \
  crates/wesley-core/src/domain/normalized_schema_definition.rs \
  's/\(\"mutation\", &roots\.mutation\),/("mutation", \&None),/' \
  ""

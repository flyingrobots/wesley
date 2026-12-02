#!/bin/sh
set -eu

wesley=$CARGO_TARGET_DIR/debug/wesley
repo=$(pwd -P)
fixture=test/fixtures/parser-diagnostics/parser-syntax-error.graphql
rev=$(git rev-parse HEAD)
git show "$rev:$fixture" >/dev/null

report() {
  name=$1
  shift
  status=0
  output=$("$@" 2>&1) || status=$?
  printf '\n%s\nexit=%s\n%s\n' "$name" "$status" "$output"
  test "$status" -eq 1
}

cd "$HOME/fixtures"
report 'A-1 directive-args (malformed operation)' "$wesley" operation directive-args --operation bad-operation.graphql --directive sample
report 'A-2 operation selections (same operation, good schema)' "$wesley" operation selections --operation bad-operation.graphql --schema good-schema.graphql
report 'A-3 explicit diff (bad --new side)' "$wesley" schema diff --old good-schema.graphql --new bad-schema.graphql
cd "$repo"
report 'A-4 revision diff from repository root' "$wesley" schema diff --schema "$fixture" --against "$rev"
cd "$repo/test/fixtures/parser-diagnostics"
report 'A-5 revision diff from nested directory' "$wesley" schema diff --schema parser-syntax-error.graphql --against "$rev"
status=0
output=$(git show "$rev:parser-syntax-error.graphql" 2>&1) || status=$?
printf '\nA-5 Git lookup of the label emitted by Wesley\nexit=%s\n%s\n' "$status" "$output"
test "$status" -ne 0
report 'A-6 revision diff with absolute path' "$wesley" schema diff --schema "$repo/$fixture" --against "$rev"
cd "$HOME/fixtures"
report 'A-7 selections with a schema that names an undefined query root' "$wesley" operation selections --operation good-operation.graphql --schema bad-root-schema.graphql

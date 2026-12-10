#!/usr/bin/env bash
# Holmes probe: which tests `cargo test -p wesley-cli-canon --locked` runs in
# the workspace at the base and at the head, and whether the moved fixtures
# and the moved test are unchanged.
#
# Oracles: Cargo's exit status and test lines; Git blob identities; a diff of
# the sorted test names (file names removed) between the two revisions.
set -euo pipefail

case_dir="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$case_dir" || exit 1
[ -f "$case_dir/header-input.json" ] || { echo "SETUP: not the case directory"; exit 2; }
scratch="$case_dir/scratch/holmes"
base=713a6cd0eee2cf7679d3d77de7baad80008f1822
head=368222116b7b24a063089b1fa5df9f7753a4cd73

run_tests() {
  local label="$1" tree="$2" expected="$3"
  local actual
  actual="$(git -C "$case_dir/$tree" rev-parse HEAD)"
  [ "$actual" = "$expected" ] || { echo "SETUP: $tree at $actual"; exit 2; }
  echo "## cargo test -p wesley-cli-canon --locked   (cwd: $tree, revision $actual)"
  set +e
  (cd "$case_dir/$tree" && CARGO_TARGET_DIR="$scratch/target-workspace-$label" \
    cargo test -p wesley-cli-canon --locked 2>&1) | tee "$scratch/workspace-$label.out" \
    | grep -v -E '^\s*(Compiling|Downloaded|Downloading)'
  local status=${PIPESTATUS[0]}
  set -e
  echo "exit=$status"
  grep -E '^test .* \.\.\. ' "$scratch/workspace-$label.out" | sed -E 's/ \.\.\. .*//' | sort \
    > "$scratch/workspace-$label.names"
  echo "## $label: $(wc -l < "$scratch/workspace-$label.names" | tr -d ' ') test lines"
  echo "## working tree after the run (must print nothing):"
  git -C "$case_dir/$tree" status --porcelain
}

run_tests base tree-holmes-base "$base"
run_tests head tree-holmes "$head"

echo "## diff of sorted test names, base against head (no output means identical)"
diff "$scratch/workspace-base.names" "$scratch/workspace-head.names" && echo "identical test names"

echo "## fixture blob identities"
t="$case_dir/tree-holmes"
for f in qw.canon.json qw.canon.sha256; do
  echo "base test/fixtures/cli-canon/$f: $(git -C "$t" rev-parse "$base:test/fixtures/cli-canon/$f")"
  echo "head crates/wesley-cli-canon/tests/fixtures/$f: $(git -C "$t" rev-parse "$head:crates/wesley-cli-canon/tests/fixtures/$f")"
done
echo "head test/fixtures/cli-canon/: $(git -C "$t" ls-tree --name-only "$head" test/fixtures/cli-canon/ | tr '\n' ' ')"
echo "schema blob base: $(git -C "$t" rev-parse "$base:schemas/wesley-cli-canon-v1.schema.json")"
echo "schema blob head: $(git -C "$t" rev-parse "$head:schemas/wesley-cli-canon-v1.schema.json")"

echo "## the moved test function: base canon_vectors.rs against head repository_schema.rs"
extract() { git -C "$t" show "$1" | awk '/^#\[test\]/{buf=$0; getline; if ($0 ~ /fn qw_canon_fixture_validates_against_draft_2020_12_schema/) {print buf; p=1}} p{print} p&&/^}/{exit}'; }
extract "$base:crates/wesley-cli-canon/tests/canon_vectors.rs" > "$scratch/moved-test-base.txt"
extract "$head:crates/wesley-cli-canon/tests/repository_schema.rs" > "$scratch/moved-test-head.txt"
echo "lines: base $(wc -l < "$scratch/moved-test-base.txt" | tr -d ' '), head $(wc -l < "$scratch/moved-test-head.txt" | tr -d ' ')"
cmp "$scratch/moved-test-base.txt" "$scratch/moved-test-head.txt" && echo "moved test function is byte-identical"

echo "## fixtures in the head archive against the head tree"
crate="$(command ls "$scratch"/target-package-head/package/*.crate)"
for f in qw.canon.json qw.canon.sha256; do
  a="$(tar -xzf "$crate" -O "wesley-cli-canon-0.4.0-alpha.2/tests/fixtures/$f" | git hash-object --stdin)"
  echo "archive tests/fixtures/$f blob: $a"
done

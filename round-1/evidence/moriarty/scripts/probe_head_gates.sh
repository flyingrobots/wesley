#!/usr/bin/env bash
# Usage: probe_head_gates.sh <case-dir>. Cheap parts of the gate at the sealed head, the moved test's
# text against the base, the publish dry run, and the share of the packaged dependency tree that only
# the excluded test uses.
set -uo pipefail
CASE="${1:?case dir}"
cd "$CASE/tree-moriarty" || exit 1
export CARGO_TERM_COLOR=never
export CARGO_TARGET_DIR="$CASE/scratch/moriarty/target-ws-head"
run() { echo "## \$ $*"; "$@" 2>&1 | grep -v -E '^\s+(Compiling|Downloaded|Downloading|Checking|Locking|Updating|Blocking) ' ; echo "## exit=${PIPESTATUS[0]}"; }
run cargo fmt --check
run cargo xtask rust-file-limits
run cargo xtask docs-check
run cargo clippy -p wesley-cli-canon --all-targets --locked -- -D warnings
run cargo publish --dry-run -p wesley-cli-canon --locked
echo "## moved test function: base canon_vectors.rs vs head repository_schema.rs (empty diff means identical)"
fn() { awk '/^#\[test\]/{buf=$0; getline; if ($0 ~ /qw_canon_fixture_validates_against_draft_2020_12_schema/) {print buf; p=1}} p{print} p&&/^}/{exit}' "$1"; }
diff <(fn "$CASE/tree-moriarty-base/crates/wesley-cli-canon/tests/canon_vectors.rs") <(fn crates/wesley-cli-canon/tests/repository_schema.rs); echo "## diff exit=$? lines=$(fn crates/wesley-cli-canon/tests/repository_schema.rs | wc -l | tr -d ' ')"
echo "## jsonschema uses in packaged files"
grep -rn jsonschema "$CASE"/scratch/moriarty/head/unpack/wesley-cli-canon-*/src "$CASE"/scratch/moriarty/head/unpack/wesley-cli-canon-*/tests | sed "s#$CASE/##g"; echo "## grep exit=$? (1 means no use)"
cd "$CASE"/scratch/moriarty/head/unpack/wesley-cli-canon-* || exit 1
export CARGO_TARGET_DIR="$CASE/scratch/moriarty/head/target-unpacked"
echo "## packages in packaged Cargo.lock: $(grep -c '^\[\[package\]\]' Cargo.lock)"
echo "## distinct packages under jsonschema: $(cargo tree --offline --locked -e normal,build -p jsonschema --prefix none 2>/dev/null | sed 's/ (\*)//' | sort -u | wc -l | tr -d ' ')"
echo "## distinct packages for all targets incl. dev: $(cargo tree --offline --locked --prefix none 2>/dev/null | grep -v '^\[' | grep -v '^$' | sed 's/ (\*)//' | sort -u | wc -l | tr -d ' ')"
echo "## distinct packages without jsonschema (pruned): $(cargo tree --offline --locked --prefix none --prune jsonschema 2>/dev/null | grep -v '^\[' | grep -v '^$' | sed 's/ (\*)//' | sort -u | wc -l | tr -d ' ')"
cd "$CASE/tree-moriarty" && echo "## dirty=$(git status --porcelain | wc -l | tr -d ' ')"

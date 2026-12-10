#!/usr/bin/env bash
# Run the xtask package's own tests (unit + integration) in Moriarty's tree,
# with Moriarty's target directory. Argument 1: transcript label.
set -u
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty/target
unset CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-moriarty || exit 99
out=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty/evidence/xtask-tests-"$1".log
start=$(date +%s)
cargo test -p xtask --locked -- packaged_tests a_cargo_configuration a_file_beside --test-threads=1 >"$out" 2>&1
code=$?
end=$(date +%s)
echo "exit=$code elapsed=$((end-start))s" >>"$out"
echo "exit=$code elapsed=$((end-start))s log=$out"

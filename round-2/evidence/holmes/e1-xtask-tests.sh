# E1: run the xtask unit and integration tests at the head, timed.
# Working directory: Holmes's worktree. Target dir: holmes/target.
set -u
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
git rev-parse HEAD > "$EV/e1-head.txt"
# Build first so timing of the test run excludes compiling xtask.
cargo test -p xtask --locked --no-run > "$EV/e1-build.out" 2>&1
echo "build exit: $?" >> "$EV/e1-build.out"
start=$(date +%s)
cargo test -p xtask --locked > "$EV/e1-test.out" 2>&1
code=$?
end=$(date +%s)
echo "exit: $code elapsed_seconds: $((end - start))" > "$EV/e1-result.txt"
cat "$EV/e1-result.txt"

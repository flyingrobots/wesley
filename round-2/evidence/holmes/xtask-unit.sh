# Run the packaged_tests unit tests in the xtask binary at the current
# worktree state, recording the diff. Argument 1: label.
set -u
LABEL=${1:?label}
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
git diff HEAD -- xtask > "$EV/$LABEL-git-diff.patch"
cargo test -p xtask --locked --bin xtask packaged_tests > "$EV/$LABEL.stdout" 2> "$EV/$LABEL.stderr"
echo "exit: $?" > "$EV/$LABEL-result.txt"
cat "$EV/$LABEL-result.txt"
grep -h "^test \|test result" "$EV/$LABEL.stdout"

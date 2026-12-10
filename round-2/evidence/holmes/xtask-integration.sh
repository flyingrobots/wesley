# Run only the xtask packaged_tests integration tests at the current
# worktree state (staged + unstaged), recording the diff against HEAD.
# Argument 1: label.
set -u
LABEL=${1:?label}
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
git diff HEAD > "$EV/$LABEL-git-diff.patch"
start=$(date +%s)
cargo test -p xtask --locked --test packaged_tests > "$EV/$LABEL.stdout" 2> "$EV/$LABEL.stderr"
code=$?
end=$(date +%s)
echo "exit: $code elapsed_seconds: $((end - start))" > "$EV/$LABEL-result.txt"
cat "$EV/$LABEL-result.txt"
grep -h "^test \|test result\|panicked\|exit status" "$EV/$LABEL.stdout" "$EV/$LABEL.stderr"

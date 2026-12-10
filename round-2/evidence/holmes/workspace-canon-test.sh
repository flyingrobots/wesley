# Control: run the wesley-cli-canon tests in the workspace (not from the
# archive) at the current worktree state. Argument 1: label.
set -u
LABEL=${1:?label}
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
git diff > "$EV/$LABEL-git-diff.patch"
cargo test -p wesley-cli-canon --locked > "$EV/$LABEL.stdout" 2> "$EV/$LABEL.stderr"
echo "exit: $?" > "$EV/$LABEL-result.txt"
cat "$EV/$LABEL-result.txt"
grep -h "Running\|test result\|qw_canon_fixture_validates" "$EV/$LABEL.stdout" "$EV/$LABEL.stderr"

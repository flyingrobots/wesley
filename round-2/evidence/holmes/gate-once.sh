# Run `cargo xtask packaged-tests` once in Holmes's worktree, timed.
# Argument 1: label for output files. Further arguments: NAME=VALUE pairs
# exported into the gate's environment (e.g. CARGO_BUILD_BUILD_DIR=...).
# Records the worktree diff so the exact mutant that ran is preserved.
set -u
LABEL=${1:?label}
shift
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
SCRATCH_PARENT="$EV/$LABEL-tmpdir"
mkdir -p "$SCRATCH_PARENT"
export TMPDIR="$SCRATCH_PARENT"
for pair in "$@"; do export "$pair"; done
echo "extra env: $*" > "$EV/$LABEL-result.txt"
git diff > "$EV/$LABEL-git-diff.patch"
start=$(date +%s)
cargo xtask packaged-tests > "$EV/$LABEL.stdout" 2> "$EV/$LABEL.stderr"
code=$?
end=$(date +%s)
echo "exit: $code elapsed_seconds: $((end - start))" >> "$EV/$LABEL-result.txt"
echo "leftover entries in TMPDIR:" >> "$EV/$LABEL-result.txt"
command ls -A "$SCRATCH_PARENT" >> "$EV/$LABEL-result.txt"
cat "$EV/$LABEL-result.txt"
tail -n 3 "$EV/$LABEL.stdout"
grep -n "couldn't read\|xtask:" "$EV/$LABEL.stderr"

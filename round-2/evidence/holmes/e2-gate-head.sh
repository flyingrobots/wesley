# E2: run `cargo xtask packaged-tests` at the head, timed, twice, with TMPDIR
# pointed at a case-owned directory so leftover scratch can be observed.
# Argument 1: a label for the output files (e.g. e2).
set -u
LABEL=${1:?label}
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
SCRATCH_PARENT="$EV/$LABEL-tmpdir"
mkdir -p "$SCRATCH_PARENT"
export TMPDIR="$SCRATCH_PARENT"
git status --short > "$EV/$LABEL-git-status.txt"
git diff > "$EV/$LABEL-git-diff.patch"
for run in 1 2; do
  start=$(date +%s)
  cargo xtask packaged-tests > "$EV/$LABEL-run$run.stdout" 2> "$EV/$LABEL-run$run.stderr"
  code=$?
  end=$(date +%s)
  echo "run $run exit: $code elapsed_seconds: $((end - start))" >> "$EV/$LABEL-result.txt"
  echo "run $run leftover entries in TMPDIR:" >> "$EV/$LABEL-result.txt"
  command ls -A "$SCRATCH_PARENT" >> "$EV/$LABEL-result.txt"
done
du -sh "$CARGO_TARGET_DIR/package" >> "$EV/$LABEL-result.txt" 2>&1
cat "$EV/$LABEL-result.txt"

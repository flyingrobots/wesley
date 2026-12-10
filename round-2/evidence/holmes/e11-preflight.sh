# E11: one full `cargo xtask preflight` at the head, with every output line
# prefixed by a Unix timestamp so each step's duration can be read off.
# TMPDIR is a case-owned directory so leftover scratch can be observed.
set -u
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
SCRATCH_PARENT=$EV/e11-tmpdir
mkdir -p "$SCRATCH_PARENT"
export TMPDIR="$SCRATCH_PARENT"
git rev-parse HEAD > "$EV/e11-head.txt"
git status --short >> "$EV/e11-head.txt"
start=$(date +%s)
cargo xtask preflight 2>&1 | while IFS= read -r line; do printf '%s %s\n' "$(date +%s)" "$line"; done > "$EV/e11-preflight.log"
code=${PIPESTATUS[0]}
end=$(date +%s)
echo "preflight exit: $code start: $start end: $end elapsed_seconds: $((end - start))" > "$EV/e11-result.txt"
echo "leftover entries in TMPDIR:" >> "$EV/e11-result.txt"
command ls -A "$SCRATCH_PARENT" >> "$EV/e11-result.txt"
cat "$EV/e11-result.txt"
grep " xtask: " "$EV/e11-preflight.log"

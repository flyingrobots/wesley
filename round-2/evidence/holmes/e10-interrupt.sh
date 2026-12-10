# E10: does an interrupted gate leave its scratch directory behind?
# Starts `cargo xtask packaged-tests` as its own process group (job control
# on), waits until the unpacked-crate build is under way, then sends SIGINT to
# the whole group, as Ctrl-C in a terminal would. Then lists and sizes what is
# left in the case-owned TMPDIR. Bounded: at most 120 s of waiting.
set -u
set -m
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
SCRATCH_PARENT=$EV/e10-tmpdir
mkdir -p "$SCRATCH_PARENT"
export TMPDIR="$SCRATCH_PARENT"
cargo xtask packaged-tests > "$EV/e10.stdout" 2> "$EV/e10.stderr" &
pid=$!
waited=0
# Wait for the inner `cargo test` to start (the label line is printed first).
until grep -q "cargo test --locked --offline" "$EV/e10.stdout" 2>/dev/null; do
  sleep 1
  waited=$((waited + 1))
  if [ "$waited" -ge 120 ]; then echo "timed out waiting"; break; fi
done
sleep 5
kill -INT -- "-$pid"
wait "$pid"
echo "gate exit after SIGINT: $?" > "$EV/e10-result.txt"
sleep 2
echo "leftover entries in TMPDIR:" >> "$EV/e10-result.txt"
command ls -A "$SCRATCH_PARENT" >> "$EV/e10-result.txt"
du -sh "$SCRATCH_PARENT" >> "$EV/e10-result.txt"
cat "$EV/e10-result.txt"

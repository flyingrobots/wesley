#!/usr/bin/env bash
# Interrupt `cargo xtask packaged-tests` on the real crate the way Ctrl-C in a
# terminal does (SIGINT to the whole foreground process group) while its
# `cargo test` build is running, then look for leftover scratch in a
# dedicated TMPDIR.
set -u
set -m   # give the background job its own process group
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty
tmp="$base/tmp/interrupt-2"
test ! -e "$tmp" || { echo "tmp exists"; exit 98; }
mkdir -p "$tmp"
export CARGO_TARGET_DIR="$base/target"
unset CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
export TMPDIR="$tmp"
cd "$base/../tree-moriarty" || exit 99
out="$base/evidence/gate-real-interrupt-2.log"
# Attempt 1 (gate-real-interrupt.log) polled the log for "Compiling", but the
# gate captures `cargo test` output until it exits, so it never matched and the
# run completed. This attempt polls for the scratch build directory instead.
cargo xtask packaged-tests >"$out" 2>&1 &
pid=$!
for _ in $(seq 1 120); do
  if compgen -G "$tmp/.tmp*/target/debug" >/dev/null; then break; fi
  sleep 1
done
sleep 15
{
  echo "--- before interrupt: TMPDIR entries and size (KiB)"
  command ls -A "$tmp"
  du -sk "$tmp"
} >>"$out"
kill -INT -- "-$pid"
wait "$pid"
code=$?
sleep 2
{
  echo "--- after interrupt: exit=$code"
  echo "TMPDIR entries:"
  command ls -A "$tmp"
  du -sk "$tmp"
} >>"$out"
echo "exit=$code log=$out"
tail -n 8 "$out"

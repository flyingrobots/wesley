#!/bin/bash
# Run the head wesley binary on every corpus descriptor; record exit and diagnostics.
set -u
bin="$1"; corpus="$2"; work="$3"
mkdir -p "$work"
for f in "$corpus"/*.json; do
  n=$(basename "$f")
  cp "$f" "$work/target-descriptor.json"
  out=$(cd "$work" && "$bin" target verify target-descriptor.json --json 2>"$work/stderr.txt"); code=$?
  human=$(cd "$work" && "$bin" --human target verify target-descriptor.json 2>&1); hcode=$?
  printf '%s\tjson_exit=%s\tstdout=%s\tstderr=%s\thuman_exit=%s\thuman=%s\n' "$n" "$code" "$(echo "$out" | tr -d '\n')" "$(tr -d '\n' < "$work/stderr.txt")" "$hcode" "$(echo "$human" | tr '\n' ' ')"
done

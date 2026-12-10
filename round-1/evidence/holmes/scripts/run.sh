#!/usr/bin/env bash
# Run one probe script and save its combined output as a transcript with
# machine-local paths rewritten: the case directory becomes $CASE and the
# home directory becomes ~. The probe's own exit status is appended.
#
# Usage: run.sh <transcript-name> <script> [args...]
set -euo pipefail

name="$1"
shift
here="$(cd "$(dirname "$0")" && pwd)"
case_dir="$(cd "$here/../../.." && pwd)"
cd "$case_dir" || exit 1
[ -f "$case_dir/header-input.json" ] || { echo "not the case directory"; exit 2; }
out="$case_dir/evidence/holmes/transcripts/$name.txt"
[ ! -e "$out" ] || { echo "transcript $name exists; choose another name"; exit 2; }

real_case="$(cd "$case_dir" && pwd -P)"
set +e
{
  echo "# command: scripts/$(basename "$1") ${*:2}"
  echo "# working directory: \$CASE"
  echo "# started: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  bash "$here/$(basename "$1")" "${@:2}" 2>&1
  echo "# probe exit status: $?"
  echo "# finished: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} | sed -e "s|$real_case|\$CASE|g" -e "s|$case_dir|\$CASE|g" -e "s|$HOME|~|g" > "$out"
set -e
echo "wrote transcripts/$name.txt"

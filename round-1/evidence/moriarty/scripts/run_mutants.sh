#!/usr/bin/env bash
# Usage: run_mutants.sh <case-dir> <owner-checkout>. Runs each mutant record in a fair copy.
set -uo pipefail
CASE="${1:?case dir}"; REPO="${2:?repo}"
cd "$CASE" || exit 1
export CARGO_TARGET_DIR="$CASE/scratch/moriarty/target-mut"
export MORIARTY_SCRIPTS="$CASE/evidence/moriarty/scripts"
export MORIARTY_UNPACK="$CASE/scratch/moriarty/mutant-escape-unpack"
for r in escape-workspace escape-archive schema digest; do
  echo "## record $r"
  python3.12 "${RUN_MUTANT:?path to baker-street scripts/run_mutant.py}" --repo "$REPO" \
    --mutant "evidence/moriarty/mutants/$r.json" --out "scratch/moriarty/mutants/$r" --timeout 900
  echo "## runner exit=$?"
done

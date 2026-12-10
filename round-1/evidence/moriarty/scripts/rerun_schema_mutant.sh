#!/usr/bin/env bash
# Usage: rerun_schema_mutant.sh <case-dir> <owner-checkout>. Reruns the schema mutant with a target
# directory of its own, because the first trial reused build output from another copy (see MORIARTY.md).
set -uo pipefail
CASE="${1:?case dir}"; REPO="${2:?repo}"
cd "$CASE" || exit 1
export CARGO_TARGET_DIR="$CASE/scratch/moriarty/target-mut-schema"
python3.12 "${RUN_MUTANT:?path to baker-street scripts/run_mutant.py}" --repo "$REPO" \
  --mutant evidence/moriarty/mutants/schema.json --out scratch/moriarty/mutants/schema-rerun --timeout 900
echo "## runner exit=$?"

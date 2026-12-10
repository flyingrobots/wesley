#!/bin/bash
# For each mutation: fresh tree from CASE/copy, apply mutation, touch test, run the two schema tests.
set -u
H=$TMPDIR/…
COPY=$TMPDIR/…
export CARGO_TARGET_DIR="$H/target" CARGO_INCREMENTAL=0
for name in "$@"; do
  tree="$H/tree-$name"
  if [ -e "$tree" ]; then echo "refusing: $tree exists"; continue; fi
  cp -R "$COPY" "$tree"
  python3 -I "$H/mutate.py" "$name" "$tree" || { echo "$name SETUP_FAILED"; continue; }
  diff -u "$COPY/schemas/wesley-target-descriptor-v1.schema.json" "$tree/schemas/wesley-target-descriptor-v1.schema.json" > "$H/runs/$name.schema.diff"
  touch "$tree/crates/wesley-core/tests/generated_json_artifacts.rs"
  (cd "$tree" && timeout 900 cargo test --locked -p wesley-core --test generated_json_artifacts target_descriptor_schema -- --nocapture) > "$H/runs/$name.stdout" 2> "$H/runs/$name.stderr"
  ec=$?
  echo "$ec" > "$H/runs/$name.exit"
  comp=$(grep -c "Compiling wesley-core v.* ($tree/crates/wesley-core)" "$H/runs/$name.stderr")
  echo "== $name exit=$ec compiling_line_names_tree=$comp"
  grep -E "^test |test result|panicked|unexpectedly|is a required|failed schemas" "$H/runs/$name.stdout" | cut -c1-300
done

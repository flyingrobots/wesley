#!/usr/bin/env bash
# Holmes probe runner, case bs-wesley-pr1106-r3-retro.
# Working directory: the assigned detached worktree at dc4928fd.
# Temporarily overwrites one tracked file (schema_roots.rs) and adds one untracked
# probe test; both are restored/removed at the end and git status is printed.
set -u
WT=$TMPDIR/…
W=$TMPDIR/…
SRC=crates/wesley-core/src/adapters/apollo/schema_roots.rs
PROBE=crates/wesley-core/tests/holmes_probe.rs
export CARGO_TARGET_DIR="$WT/target" CARGO_INCREMENTAL=0
cd "$WT" || exit 90

run() { # name, command...
  local name=$1
  shift
  "$@" >"$W/$name.txt" 2>&1
  local status=$?
  echo "exit=$status" >>"$W/$name.txt"
  echo "$name exit=$status"
}

cp "$W/holmes_probe.rs" "$PROBE"

# 1. head: probe
run run-02-head-probe cargo test -p wesley-core --test holmes_probe -- --nocapture --test-threads=1

# 2. base source of the one changed production file
git show 4a9b8a91c79142d504bec45305dccf5e326c4072:"$SRC" >"$W/schema_roots.base.rs"
cp "$W/schema_roots.base.rs" "$SRC"
run run-03-base-explicit_schema_roots cargo test -p wesley-core --test explicit_schema_roots
run run-04-base-probe cargo test -p wesley-core --test holmes_probe -- --nocapture --test-threads=1

# 3. mutant implicit-roots-ignore-type-extensions: head source, minus the extension arm
git show dc4928fdcc1148c68827347b52df6a5600d79f5f:"$SRC" >"$W/schema_roots.head.rs"
python3 - "$W/schema_roots.head.rs" "$W/schema_roots.mutant-implicit-roots-ignore-type-extensions.rs" <<'PY'
import sys
text = open(sys.argv[1]).read()
needle = "            cst::Definition::ObjectTypeExtension(node) => node.name(),\n            _ => continue,\n"
assert text.count(needle) == 1, text.count(needle)
open(sys.argv[2], "w").write(text.replace(needle, "            _ => continue,\n"))
PY
echo "mutant1 prepare exit=$?"
cp "$W/schema_roots.mutant-implicit-roots-ignore-type-extensions.rs" "$SRC"
run run-05-mutant-ignore-type-extensions cargo test -p wesley-core --test explicit_schema_roots

# 4. mutant implicit-roots-always-default: implicit form returns all three default names
python3 - "$W/schema_roots.head.rs" "$W/schema_roots.mutant-implicit-roots-always-default.rs" <<'PY'
import sys
text = open(sys.argv[1]).read()
needle = "    let default_root = |name: &str| object_type_names.contains(name).then(|| name.to_string());\n"
assert text.count(needle) == 1, text.count(needle)
open(sys.argv[2], "w").write(text.replace(needle, "    let default_root = |name: &str| (!object_type_names.contains(\"\")).then(|| name.to_string());\n"))
PY
echo "mutant2 prepare exit=$?"
cp "$W/schema_roots.mutant-implicit-roots-always-default.rs" "$SRC"
run run-06-mutant-always-default cargo test -p wesley-core --test explicit_schema_roots

# 5. mutant extension-resets-implicit: any schema extension with bindings also counts as a definition
python3 - "$W/schema_roots.head.rs" "$W/schema_roots.mutant-extension-counts-as-definition.rs" <<'PY'
import sys
text = open(sys.argv[1]).read()
needle = "        .any(|def| matches!(def, cst::Definition::SchemaDefinition(_)));\n"
assert text.count(needle) == 1, text.count(needle)
open(sys.argv[2], "w").write(text.replace(needle, "        .any(|def| matches!(def, cst::Definition::SchemaDefinition(_) | cst::Definition::SchemaExtension(_)));\n"))
PY
echo "mutant3 prepare exit=$?"
cp "$W/schema_roots.mutant-extension-counts-as-definition.rs" "$SRC"
run run-07-mutant-extension-counts-as-definition cargo test -p wesley-core --test explicit_schema_roots

# 6. restore head bytes, remove probe, full wesley-core suite at head
cp "$W/schema_roots.head.rs" "$SRC"
rm "$PROBE"
git status --porcelain >"$W/run-08-git-status-after-restore.txt" 2>&1
echo "git status bytes=$(wc -c <"$W/run-08-git-status-after-restore.txt")"
run run-09-head-wesley-core-all cargo test -p wesley-core
git status --porcelain
echo "final status exit=$?"

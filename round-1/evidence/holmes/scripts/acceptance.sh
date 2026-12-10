#!/usr/bin/env bash
# Holmes probe: the issue #1120 acceptance command at one revision.
#
# Usage: acceptance.sh <label> <worktree-name> <expected-commit>
#   label          names the scratch directories and the transcript
#   worktree-name  a detached worktree directory under the case directory
#
# Steps: cargo package -p wesley-cli-canon (as the issue writes it, no flags),
# list the archive, unpack it into an empty scratch directory outside any
# Cargo workspace, then run `cargo test` and `cargo test --doc` there.
# The oracle is Cargo's exit status and its test result lines.
# Every exit status is printed; the script itself does not stop on a failing
# cargo test, because a failing test run is a result here, not a setup error.
set -euo pipefail

label="$1"
tree_name="$2"
expected="$3"

case_dir="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$case_dir" || exit 1
[ -f "$case_dir/header-input.json" ] || { echo "SETUP: not the case directory"; exit 2; }

tree="$case_dir/$tree_name"
scratch="$case_dir/scratch/holmes"
pkg_target="$scratch/target-package-$label"
unpack="$scratch/unpacked-$label"
test_target="$scratch/target-unpacked"

actual="$(git -C "$tree" rev-parse HEAD)"
[ "$actual" = "$expected" ] || { echo "SETUP: $tree_name is at $actual, expected $expected"; exit 2; }
dirty="$(git -C "$tree" status --porcelain | wc -l | tr -d ' ')"
echo "## revision: $actual (dirty files: $dirty)"
echo "## toolchain: $(cd "$tree" && rustc --version) / $(cd "$tree" && cargo --version)"

[ ! -e "$unpack" ] || { echo "SETUP: $unpack already exists"; exit 2; }
mkdir -p "$unpack"

echo "## cargo package -p wesley-cli-canon   (cwd: $tree_name)"
set +e
(cd "$tree" && CARGO_TARGET_DIR="$pkg_target" cargo package -p wesley-cli-canon 2>&1)
status=$?
set -e
echo "exit=$status"
[ "$status" -eq 0 ] || { echo "SETUP: cargo package failed"; exit 2; }

crate="$(command ls "$pkg_target"/package/*.crate)"
echo "## archive: $(basename "$crate") sha256=$(shasum -a 256 "$crate" | cut -d' ' -f1) bytes=$(wc -c < "$crate" | tr -d ' ')"
echo "## packaged files"
tar -tzf "$crate" | sort
echo "## file count: $(tar -tzf "$crate" | wc -l | tr -d ' ')"

tar -xzf "$crate" -C "$unpack"
root="$(command ls -d "$unpack"/*/)"
echo "## unpacked to: ${root%/}"
echo "## enclosing workspace check (must print nothing):"
dir="$(dirname "${root%/}")"
while [ "$dir" != "/" ]; do
  [ ! -e "$dir/Cargo.toml" ] || echo "FOUND $dir/Cargo.toml"
  dir="$(dirname "$dir")"
done
git -C "$tree" status --porcelain

echo "## packaged Cargo.toml: target sections"
grep -n -E '^\[|^auto|^name = |^path = ' "${root}Cargo.toml" || true

echo "## cargo test   (cwd: unpacked archive)"
set +e
(cd "$root" && CARGO_TARGET_DIR="$test_target" cargo test 2>&1)
status=$?
set -e
echo "exit=$status"

echo "## cargo test --doc   (cwd: unpacked archive)"
set +e
(cd "$root" && CARGO_TARGET_DIR="$test_target" cargo test --doc 2>&1)
status=$?
set -e
echo "exit=$status"

echo "## Cargo.lock in the unpacked archive after the runs, against the archive's copy"
tar -xzf "$crate" -O "$(basename "${root%/}")/Cargo.lock" | cmp - "${root}Cargo.lock" && echo "Cargo.lock unchanged"

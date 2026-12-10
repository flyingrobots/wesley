#!/usr/bin/env bash
# Usage: probe_package.sh <case-dir> <tree-name> <label>
# Packages wesley-cli-canon from <case-dir>/<tree-name>, unpacks the .crate into
# <case-dir>/scratch/moriarty/<label>/unpack (outside any cargo workspace) and runs
# cargo test variants there. Prints every command and its exit status.
set -uo pipefail
CASE="${1:?case dir}"; TREE="${2:?tree}"; LABEL="${3:?label}"
cd "$CASE/$TREE" || exit 1
[ -f crates/wesley-cli-canon/Cargo.toml ] || { echo "not a wesley tree"; exit 1; }
OUT="$CASE/scratch/moriarty/$LABEL"
[ -e "$OUT" ] && { echo "refusing: $OUT exists"; exit 1; }
mkdir -p "$OUT/unpack"
export CARGO_TARGET_DIR="$OUT/target-pkg"
export CARGO_TERM_COLOR=never
echo "## revision: $(git rev-parse HEAD) dirty=$(git status --porcelain | wc -l | tr -d ' ')"
echo "## toolchain: $(cargo --version) / $(rustc --version)"
run() { echo "## \$ $*"; "$@" 2>&1 | grep -v -E '^\s+(Compiling|Downloaded|Downloading|Checking|Locking|Updating|Blocking) ' ; local s=${PIPESTATUS[0]}; echo "## exit=$s"; return 0; }
run cargo package -p wesley-cli-canon
run cargo package -p wesley-cli-canon --locked
CRATE=$(command ls "$CARGO_TARGET_DIR"/package/wesley-cli-canon-*.crate | head -1)
echo "## crate sha256: $(shasum -a 256 "$CRATE" | cut -d' ' -f1)  bytes=$(wc -c < "$CRATE" | tr -d ' ')"
echo "## packaged files"; tar -tzf "$CRATE" | sort
tar -xzf "$CRATE" -C "$OUT/unpack"
echo "## dirty after package=$(git status --porcelain | wc -l | tr -d ' ')"
cd "$OUT/unpack"/wesley-cli-canon-* || exit 1
echo "## cwd (relative to case): ${PWD#"$CASE"/}"
export CARGO_TARGET_DIR="$OUT/target-unpacked"
run cargo test
run cargo test --locked --offline
run cargo test --doc
run cargo test --release --locked --offline
run cargo test --all-targets --all-features --locked --offline
run cargo clippy --all-targets --locked --offline -- -D warnings

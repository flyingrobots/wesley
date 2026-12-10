#!/usr/bin/env bash
# Run the head's xtask binary `packaged-tests` in a stand-in workspace.
# Argument 1: fixture directory name under moriarty/fixtures.
# Argument 2: transcript label.
# Ambient target/build dir variables are removed, as the integration tests do.
set -u
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty
xtask="$base/target/debug/xtask"
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR
cd "$base/fixtures/$1" || exit 99
out="$base/evidence/gate-standin-$2.log"
"$xtask" packaged-tests >"$out" 2>&1
code=$?
echo "exit=$code" >>"$out"
echo "exit=$code log=$out"

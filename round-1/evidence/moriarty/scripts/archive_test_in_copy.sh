#!/usr/bin/env bash
# Run from the root of a wesley source copy. Packages wesley-cli-canon, unpacks the
# archive into "$1" (which must be outside any cargo workspace) and runs cargo test there.
set -euo pipefail
OUT="${1:?unpack dir outside any workspace}"
[ -f crates/wesley-cli-canon/Cargo.toml ] || { echo "not a wesley tree"; exit 2; }
[ -e "$OUT" ] && { echo "refusing: unpack dir exists"; exit 2; }
mkdir -p "$OUT"
export CARGO_TERM_COLOR=never
cargo package -p wesley-cli-canon --locked --allow-dirty --no-verify
CRATE=$(command ls "${CARGO_TARGET_DIR:-target}"/package/wesley-cli-canon-*.crate | head -1)
tar -xzf "$CRATE" -C "$OUT"
cd "$OUT"/wesley-cli-canon-*
CARGO_TARGET_DIR="$OUT/target" cargo test --locked --offline

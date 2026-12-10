# E9: issue #1120 acceptance command by hand, independent of the xtask gate:
# `cargo package -p wesley-cli-canon --locked`, unpack outside the workspace,
# plain `cargo test` there (no --offline, no env overrides other than a fresh
# CARGO_TARGET_DIR in the case directory). Also lists the package contents
# and measures the size of a fresh build of the unpacked crate, which is
# what the gate builds in its scratch directory on every run.
set -u
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
OUT=$EV/e9
mkdir -p "$OUT/unpacked"
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
cargo package -p wesley-cli-canon --list --locked > "$OUT/package-list.txt" 2> "$OUT/package-list.stderr"
echo "list exit: $?" > "$OUT/result.txt"
cargo package -p wesley-cli-canon --locked > "$OUT/package.stdout" 2> "$OUT/package.stderr"
echo "package exit: $?" >> "$OUT/result.txt"
shasum -a 256 "$CARGO_TARGET_DIR/package/wesley-cli-canon-0.4.0-alpha.2.crate" >> "$OUT/result.txt"
tar -xzf "$CARGO_TARGET_DIR/package/wesley-cli-canon-0.4.0-alpha.2.crate" -C "$OUT/unpacked"
echo "tar exit: $?" >> "$OUT/result.txt"
cd "$OUT/unpacked/wesley-cli-canon-0.4.0-alpha.2" || exit 98
export CARGO_TARGET_DIR="$OUT/fresh-target"
start=$(date +%s)
cargo test > "$OUT/test.stdout" 2> "$OUT/test.stderr"
code=$?
end=$(date +%s)
echo "cargo test exit: $code elapsed_seconds: $((end - start))" >> "$OUT/result.txt"
du -sh "$OUT/fresh-target" >> "$OUT/result.txt"
grep -c "Compiling" "$OUT/test.stderr" >> "$OUT/result.txt"
cat "$OUT/result.txt"
grep -h "test result" "$OUT/test.stdout"

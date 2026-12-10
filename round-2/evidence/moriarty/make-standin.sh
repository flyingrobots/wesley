#!/usr/bin/env bash
# Create a stand-in workspace (same shape as xtask/tests/packaged_tests.rs:
# one member crates/wesley-cli-canon, no dependencies, one passing test,
# and outside.txt in the workspace but outside the crate).
# Argument 1: a new directory name under moriarty/fixtures (must not exist).
# Argument 2: variant: bench | example | feature | control | runtime
set -eu
base=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty/fixtures
root="$base/$1"
test ! -e "$root"
mkdir -p "$root/crates/wesley-cli-canon/src" "$root/crates/wesley-cli-canon/tests"
printf '[workspace]\nresolver = "3"\nmembers = ["crates/wesley-cli-canon"]\n' >"$root/Cargo.toml"
printf 'version = 4\n\n[[package]]\nname = "wesley-cli-canon"\nversion = "0.0.0"\n' >"$root/Cargo.lock"
printf 'in the workspace, not in the crate\n' >"$root/outside.txt"
manifest='[package]\nname = "wesley-cli-canon"\nversion = "0.0.0"\nedition = "2024"\ndescription = "Stand-in"\nlicense = "Apache-2.0"\n'
printf '//! Stand-in.\n' >"$root/crates/wesley-cli-canon/src/lib.rs"
printf '#[test]\nfn passes() {}\n' >"$root/crates/wesley-cli-canon/tests/reads.rs"
case "$2" in
  bench)
    # A bench target that reads a workspace file outside the crate.
    mkdir -p "$root/crates/wesley-cli-canon/benches"
    printf "${manifest}"'\n[[bench]]\nname = "b"\nharness = false\n' >"$root/crates/wesley-cli-canon/Cargo.toml"
    printf 'const _OUTSIDE: &str = include_str!("../../../outside.txt");\nfn main() {}\n' >"$root/crates/wesley-cli-canon/benches/b.rs"
    ;;
  example)
    mkdir -p "$root/crates/wesley-cli-canon/examples"
    printf "${manifest}" >"$root/crates/wesley-cli-canon/Cargo.toml"
    printf 'const _OUTSIDE: &str = include_str!("../../../outside.txt");\nfn main() {}\n' >"$root/crates/wesley-cli-canon/examples/e.rs"
    ;;
  feature)
    # A test that reads outside the crate only under a non-default feature.
    printf "${manifest}"'\n[features]\nextra = []\n' >"$root/crates/wesley-cli-canon/Cargo.toml"
    printf '#[cfg(feature = "extra")]\nconst _OUTSIDE: &str = include_str!("../../../outside.txt");\n#[test]\nfn passes() {}\n' >"$root/crates/wesley-cli-canon/tests/reads.rs"
    ;;
  runtime)
    # A test that reads outside the crate at run time and fails, in a second
    # target after a passing one.
    printf "${manifest}" >"$root/crates/wesley-cli-canon/Cargo.toml"
    printf '#[test]\nfn reads_at_run_time() {\n    std::fs::read_to_string("../../outside.txt").unwrap();\n}\n' >"$root/crates/wesley-cli-canon/tests/zz_runtime.rs"
    ;;
  doc)
    # A documentation example that reads outside the crate. Its failure is a
    # doctest failure reported after the passing integration test target.
    printf "${manifest}" >"$root/crates/wesley-cli-canon/Cargo.toml"
    printf '//! Stand-in.\n//!\n//! ```\n//! let _o = include_str!("../../../outside.txt");\n//! ```\n' >"$root/crates/wesley-cli-canon/src/lib.rs"
    ;;
  control)
    printf "${manifest}" >"$root/crates/wesley-cli-canon/Cargo.toml"
    ;;
  *) echo "unknown variant $2"; exit 2 ;;
esac
echo "created $root ($2)"

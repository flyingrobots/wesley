#!/usr/bin/env python3
"""Adversarial probes for Baker Street wesley-pr1130-r7 (Moriarty)."""

import os
import pathlib
import shutil
import stat
import subprocess
import sys
import tempfile

BASE = pathlib.Path("$TMPDIR/…")
SUBJECT = pathlib.Path("$TMPDIR/…")
XTASK = pathlib.Path("$TMPDIR/…")
REAL_CARGO = shutil.which("cargo")
REAL_TAR = shutil.which("tar")


def chmod_tree_writable(path: pathlib.Path) -> None:
    if not path.exists():
        return
    for root, dirs, files in os.walk(path):
        os.chmod(root, 0o700)
        for d in dirs:
            try:
                os.chmod(os.path.join(root, d), 0o700)
            except OSError:
                pass
        for f in files:
            try:
                os.chmod(os.path.join(root, f), 0o600)
            except OSError:
                pass


def make_standin_workspace(root: pathlib.Path, test_code: str) -> None:
    if root.exists():
        chmod_tree_writable(root)
        shutil.rmtree(root)
    crate = root / "crates" / "wesley-cli-canon"
    (crate / "src").mkdir(parents=True)
    (crate / "tests").mkdir(parents=True)
    (root / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["crates/wesley-cli-canon"]\n'
    )
    (root / "Cargo.lock").write_text(
        'version = 4\n\n[[package]]\nname = "wesley-cli-canon"\nversion = "0.0.0"\n'
    )
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "wesley-cli-canon"\nversion = "0.0.0"\nedition = "2024"\n'
        'description = "Probe"\nlicense = "Apache-2.0"\n'
    )
    (crate / "src" / "lib.rs").write_text("//! Probe.\n")
    (crate / "tests" / "probe.rs").write_text(test_code)


def run_case(name: str, cmd: list[str], cwd: pathlib.Path, env: dict[str, str]) -> subprocess.CompletedProcess:
    proc = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=60)
    print(f"=== {name} ===")
    print(f"exit: {proc.returncode}")
    print(f"stdout:\n{proc.stdout.strip()}")
    print(f"stderr:\n{proc.stderr.strip()}")
    print()
    return proc


def probe_p1_errors() -> None:
    ws = BASE / "p1-ws"
    make_standin_workspace(ws, "#[test]\nfn passes() {}\n")

    # P1a: Empty PATH -> cargo metadata spawn fails -> Error::WithSource -> EXIT_FAILURE (1)
    empty_bin = BASE / "empty-bin"
    empty_bin.mkdir(parents=True, exist_ok=True)
    env = {k: v for k, v in os.environ.items() if k != "PATH"}
    env["PATH"] = str(empty_bin)
    run_case("P1a: empty PATH (cargo spawn fails in captured)", [str(XTASK), "packaged-tests"], ws, env)

    # P1b: PATH with cargo wrapper (invoking real cargo) but NO tar -> tar spawn fails -> Error::WithSource -> EXIT_FAILURE (1)
    cargo_only_bin = BASE / "cargo-only-bin"
    if cargo_only_bin.exists():
        shutil.rmtree(cargo_only_bin)
    cargo_only_bin.mkdir(parents=True)
    # Use a symlink to real cargo and real rustc so cargo package works, but omit tar
    real_rustc = shutil.which("rustc")
    os.symlink(REAL_CARGO, cargo_only_bin / "cargo")
    os.symlink(real_rustc, cargo_only_bin / "rustc")
    # Also symlink cc/ld or keep system bins without tar? On macOS cc is in /usr/bin where tar also lives.
    # For a stand-in crate with zero deps, cargo package --verify compiles src/lib.rs (rlib, no linker needed!).
    env = dict(os.environ)
    env["PATH"] = str(cargo_only_bin)
    run_case("P1b: cargo-only PATH (tar spawn fails in captured)", [str(XTASK), "packaged-tests"], ws, env)

    # P1c: Nonexistent TMPDIR -> tempfile::tempdir() fails -> Error::WithSource -> EXIT_FAILURE (1)
    env = dict(os.environ)
    env["TMPDIR"] = str(BASE / "nonexistent-tmpdir-xyz")
    run_case("P1c: nonexistent TMPDIR (tempdir fails)", [str(XTASK), "packaged-tests"], ws, env)

    # P1d: Self-deleting cargo shim: succeeds on `cargo metadata`, then deletes itself so `run_command("cargo", ["package", ...])` hits spawn error!
    vanish_bin = BASE / "vanish-cargo-bin"
    if vanish_bin.exists():
        shutil.rmtree(vanish_bin)
    vanish_bin.mkdir(parents=True)
    shim = vanish_bin / "cargo"
    shim.write_text(
        f"#!/bin/sh\n"
        f"if [ \"$1\" = \"metadata\" ]; then\n"
        f"  rm -f \"{shim}\"\n"
        f"  exec \"{REAL_CARGO}\" \"$@\"\n"
        f"fi\n"
        f"exit 99\n"
    )
    shim.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(vanish_bin)
    run_case("P1d: self-deleting cargo shim (run_command spawn fails)", [str(XTASK), "packaged-tests"], ws, env)

    # P1e: cargo shim printing non-JSON for `cargo metadata` -> parse_workspace_metadata -> Error::WithSource -> EXIT_FAILURE (1)
    badjson_bin = BASE / "badjson-cargo-bin"
    if badjson_bin.exists():
        shutil.rmtree(badjson_bin)
    badjson_bin.mkdir(parents=True)
    bshim = badjson_bin / "cargo"
    bshim.write_text("#!/bin/sh\necho 'NOT JSON AT ALL'\nexit 0\n")
    bshim.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(badjson_bin)
    run_case("P1e: non-JSON cargo metadata (parse_workspace_metadata)", [str(XTASK), "packaged-tests"], ws, env)


def probe_p2_close_scratch() -> None:
    lock_snippet = r'''
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

fn lock_scratch_dir() {
    let target = PathBuf::from(std::env::var("CARGO_TARGET_DIR").unwrap());
    let locked = target.join("locked_subdir");
    fs::create_dir_all(&locked).unwrap();
    fs::write(locked.join("pinned.txt"), "cannot unlink").unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
}
'''

    # P2a: passing run + scratch removal fails
    ws_pass = BASE / "p2a-ws"
    tmp_pass = BASE / "p2a-tmp"
    if tmp_pass.exists():
        chmod_tree_writable(tmp_pass)
        shutil.rmtree(tmp_pass)
    tmp_pass.mkdir(parents=True)
    make_standin_workspace(
        ws_pass,
        lock_snippet + "\n#[test]\nfn passes_and_locks_scratch() {\n    lock_scratch_dir();\n}\n",
    )
    env = dict(os.environ)
    env["TMPDIR"] = str(tmp_pass)
    try:
        run_case("P2a: passing run where TempDir::close() fails", [str(XTASK), "packaged-tests"], ws_pass, env)
    finally:
        chmod_tree_writable(tmp_pass)
        shutil.rmtree(tmp_pass, ignore_errors=True)

    # P2b: failing run + scratch removal fails
    ws_fail = BASE / "p2b-ws"
    tmp_fail = BASE / "p2b-tmp"
    if tmp_fail.exists():
        chmod_tree_writable(tmp_fail)
        shutil.rmtree(tmp_fail)
    tmp_fail.mkdir(parents=True)
    make_standin_workspace(
        ws_fail,
        lock_snippet
        + '\n#[test]\nfn fails_and_locks_scratch() {\n    lock_scratch_dir();\n    panic!("deliberate test failure");\n}\n',
    )
    env = dict(os.environ)
    env["TMPDIR"] = str(tmp_fail)
    try:
        run_case("P2b: failing run where TempDir::close() also fails", [str(XTASK), "packaged-tests"], ws_fail, env)
    finally:
        chmod_tree_writable(tmp_fail)
        shutil.rmtree(tmp_fail, ignore_errors=True)


def probe_p3_integration_tool_check() -> None:
    # Find compiled integration test binary
    candidates = list(
        pathlib.Path("$TMPDIR/…").rglob(
            "packaged_tests-*"
        )
    )
    test_bins = [p for p in candidates if p.is_file() and os.access(p, os.X_OK) and not p.name.endswith(".d")]
    if not test_bins:
        print("ERROR: integration test binary not found")
        return
    test_bin = test_bins[0]
    print(f"Using integration test binary: {test_bin}\n")

    # P3a: PATH with cargo only, no tar
    bin_no_tar = BASE / "p3-no-tar"
    if bin_no_tar.exists():
        shutil.rmtree(bin_no_tar)
    bin_no_tar.mkdir(parents=True)
    os.symlink(REAL_CARGO, bin_no_tar / "cargo")
    env = dict(os.environ)
    env["PATH"] = str(bin_no_tar)
    run_case(
        "P3a: integration test with missing tar on PATH",
        [str(test_bin), "a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file", "--nocapture"],
        SUBJECT,
        env,
    )

    # P3b: PATH with cargo + failing tar (--version exits 1)
    bin_bad_tar = BASE / "p3-bad-tar"
    if bin_bad_tar.exists():
        shutil.rmtree(bin_bad_tar)
    bin_bad_tar.mkdir(parents=True)
    os.symlink(REAL_CARGO, bin_bad_tar / "cargo")
    bad_tar = bin_bad_tar / "tar"
    bad_tar.write_text("#!/bin/sh\necho 'broken tar' >&2\nexit 1\n")
    bad_tar.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bin_bad_tar)
    run_case(
        "P3b: integration test with failing tar --version on PATH",
        [str(test_bin), "a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file", "--nocapture"],
        SUBJECT,
        env,
    )


if __name__ == "__main__":
    probe_p1_errors()
    probe_p2_close_scratch()
    probe_p3_integration_tool_check()

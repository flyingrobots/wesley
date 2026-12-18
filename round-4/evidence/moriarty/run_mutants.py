#!/usr/bin/env python3
"""Run 5 bounded mutants on a git-archive fair copy of 16c6deac4f39969464947ffdf28caa962749689a."""

import hashlib
import json
import os
import pathlib
import shutil
import subprocess

SUBJECT = pathlib.Path("$TMPDIR/…")
BASE_HEAD = "16c6deac4f39969464947ffdf28caa962749689a"
OUT_ROOT = pathlib.Path("$TMPDIR/…")
TARGET_DIR = pathlib.Path("$TMPDIR/…")

MUTANTS = [
    {
        "name": "packaged-tests-drops-scratch-without-close",
        "file": "xtask/src/packaged_tests.rs",
        "old": """fn close_scratch(scratch: tempfile::TempDir, outcome: Result<(), Error>) -> Result<(), Error> {
    let path = scratch.path().to_path_buf();
    finish_with_cleanup(&path, outcome, || scratch.close(), &mut std::io::stderr())
}""",
        "new": """fn close_scratch(scratch: tempfile::TempDir, outcome: Result<(), Error>) -> Result<(), Error> {
    let path = scratch.path().to_path_buf();
    drop(scratch);
    finish_with_cleanup(&path, outcome, || Ok(()), &mut std::io::stderr())
}""",
        "cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--bin", "xtask", "packaged_tests", "--", "--nocapture"],
        "also_cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--test", "packaged_tests", "--", "--nocapture"],
        "expected_red": "a test detects that close_scratch dropped TempDir instead of calling TempDir::close()",
    },
    {
        "name": "packaged-tests-swallows-close-error-in-finish",
        "file": "xtask/src/packaged_tests.rs",
        "old": """        (Ok(()), Err(source)) => Err(Error::with_source(
            format!(
                "failed to remove scratch directory {}",
                scratch_path.display()
            ),
            source,
        )),""",
        "new": """        (Ok(()), Err(_source)) => Ok(()),""",
        "cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--bin", "xtask", "packaged_tests"],
        "expected_red": "passing_run_reports_scratch_removal_failure_with_path_and_source fails",
    },
    {
        "name": "packaged-tests-stringifies-json-source",
        "file": "xtask/src/packaged_tests.rs",
        "old": """fn parse_workspace_metadata(label: &str, stdout: &[u8]) -> Result<serde_json::Value, Error> {
    serde_json::from_slice(stdout)
        .map_err(|source| Error::with_source(format!("`{label}` did not print JSON"), source))
}""",
        "new": """fn parse_workspace_metadata(label: &str, stdout: &[u8]) -> Result<serde_json::Value, Error> {
    serde_json::from_slice(stdout)
        .map_err(|source| Error::Usage(format!("`{label}` did not print JSON: {source}")))
}""",
        "cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--bin", "xtask", "packaged_tests"],
        "expected_red": "packaged_tests_errors_preserve_their_underlying_source fails",
    },
    {
        "name": "packaged-tests-tool-check-ignores-path-override",
        "file": "xtask/tests/packaged_tests.rs",
        "old": """    if let Some(path) = path_env {
        command.env("PATH", path);
    }""",
        "new": """    let _ = path_env;""",
        "cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--test", "packaged_tests", "missing_required_tool_on_path_is_reported_by_name"],
        "expected_red": "missing_required_tool_on_path_is_reported_by_name fails when PATH override is ignored",
    },
    {
        "name": "packaged-tests-tempdir-error-stringified",
        "file": "xtask/src/packaged_tests.rs",
        "old": """    let scratch = tempfile::tempdir()
        .map_err(|source| Error::with_source("failed to create a scratch directory", source))?;""",
        "new": """    let scratch = tempfile::tempdir()
        .map_err(|source| Error::Usage(format!("failed to create a scratch directory: {source}")))?;""",
        "cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--bin", "xtask", "packaged_tests"],
        "also_cmd": ["cargo", "test", "-p", "xtask", "--locked", "--offline", "--test", "packaged_tests"],
        "expected_red": "a test detects that tempfile::tempdir() error was stringified into Error::Usage",
    },
]


def export_fair_copy(dest: pathlib.Path) -> None:
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True)
    archive = subprocess.run(
        ["git", "archive", "--format=tar", BASE_HEAD],
        cwd=SUBJECT,
        capture_output=True,
        check=True,
    )
    subprocess.run(["tar", "-xf", "-"], cwd=dest, input=archive.stdout, check=True)


def run_mutant(m: dict) -> dict:
    mdir = OUT_ROOT / m["name"]
    if mdir.exists():
        shutil.rmtree(mdir)
    mdir.mkdir(parents=True)
    fc = mdir / "fair-copy"
    export_fair_copy(fc)

    target_file = fc / m["file"]
    original = target_file.read_text()
    assert m["old"] in original, f"old snippet not found in {m['file']}"
    mutated = original.replace(m["old"], m["new"], 1)
    target_file.write_text(mutated)

    # Generate unified diff patch for record
    diff_proc = subprocess.run(
        ["diff", "-u", str(SUBJECT / m["file"]), str(target_file)],
        capture_output=True,
        text=True,
    )
    patch_bytes = diff_proc.stdout.encode("utf-8")
    (mdir / "mutant.patch").write_bytes(patch_bytes)
    patch_sha = hashlib.sha256(patch_bytes).hexdigest()

    env = dict(os.environ)
    env["CARGO_TARGET_DIR"] = str(TARGET_DIR)

    p1 = subprocess.run(m["cmd"], cwd=fc, env=env, capture_output=True, text=True, timeout=120)
    (mdir / "stdout.txt").write_text(p1.stdout)
    (mdir / "stderr.txt").write_text(p1.stderr)

    result = {
        "name": m["name"],
        "base_head": BASE_HEAD,
        "patch_sha256": patch_sha,
        "command": m["cmd"],
        "exit_code": p1.returncode,
        "outcome": "PASSED" if p1.returncode == 0 else "FAILED",
        "expected_red": m["expected_red"],
    }

    if "also_cmd" in m and p1.returncode == 0:
        p2 = subprocess.run(m["also_cmd"], cwd=fc, env=env, capture_output=True, text=True, timeout=120)
        (mdir / "also_stdout.txt").write_text(p2.stdout)
        (mdir / "also_stderr.txt").write_text(p2.stderr)
        result["also_command"] = m["also_cmd"]
        result["also_exit_code"] = p2.returncode
        result["also_outcome"] = "PASSED" if p2.returncode == 0 else "FAILED"

    (mdir / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    # Clean fair-copy source to keep disk light (patch + result + outputs retained)
    shutil.rmtree(fc)
    return result


if __name__ == "__main__":
    OUT_ROOT.mkdir(parents=True, exist_ok=True)
    results = []
    for m in MUTANTS:
        r = run_mutant(m)
        results.append(r)
        print(json.dumps(r, indent=2))

#!/usr/bin/env python3
"""Moriarty Round 3 calibration and oracle-weakness mutant runner for PR #1114."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

BASE_HEAD = "719c2893c00169b5b4dc242bb093c55391ed456f"
REPO = Path("$TMPDIR/…")
MUTANTS_ROOT = Path("$TMPDIR/…")
TARGET_DIR = Path("$TMPDIR/…")
PROBES_DIR = Path("$TMPDIR/…")

RELEASE_CRATES_TEST_CMD = [
    "cargo",
    "test",
    "--locked",
    "--offline",
    "-p",
    "xtask",
    "--bin",
    "xtask",
    "release_crates::tests",
]

ALL_XTASK_UNIT_TESTS_CMD = [
    "cargo",
    "test",
    "--locked",
    "--offline",
    "-p",
    "xtask",
    "--bin",
    "xtask",
]

MUTANTS = [
    # --- Set 1: Calibration mutants expected to be KILLED ---
    {
        "name": "verify-after-publish",
        "kind": "calibration",
        "file": "xtask/src/publish.rs",
        "old": """\
    if checks == PreUploadChecks::Run {
        verify()?;
    }
    for publish_crate in PUBLISH_CRATES {
        publish(publish_crate)?;
    }""",
        "new": """\
    for publish_crate in PUBLISH_CRATES {
        publish(publish_crate)?;
    }
    if checks == PreUploadChecks::Run {
        verify()?;
    }""",
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "both every_crate_without_dependencies_is_verified_before_any_upload and pre_upload_verification_failure_prevents_any_publication must fail",
    },
    {
        "name": "swallow-verify-error",
        "kind": "calibration",
        "file": "xtask/src/publish.rs",
        "old": """\
    if checks == PreUploadChecks::Run {
        verify()?;
    }""",
        "new": """\
    if checks == PreUploadChecks::Run {
        let _ = verify();
    }""",
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "pre_upload_verification_failure_prevents_any_publication must fail with Ok(()) instead of Err(CommandFailed { code: 101 })",
    },
    {
        "name": "drop-cli-canon-from-verified-package-args",
        "kind": "calibration",
        "file": "xtask/src/release_crates.rs",
        "old": """\
    "wesley-ir",
    "-p",
    "wesley-cli-canon",
    "-p",
    "wesley-core",""",
        "new": """\
    "wesley-ir",
    "-p",
    "wesley-core",""",
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "every_crate_without_dependencies_is_verified_before_any_upload must fail naming wesley-cli-canon",
    },
    {
        "name": "flip-pre-upload-checks-condition",
        "kind": "calibration",
        "file": "xtask/src/publish.rs",
        "old": "    if checks == PreUploadChecks::Run {",
        "new": "    if checks == PreUploadChecks::Skip {",
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "both every_crate_without_dependencies_is_verified_before_any_upload and pre_upload_verification_failure_prevents_any_publication must fail",
    },
    {
        "name": "swallow-package-step-error-in-artifact-check",
        "kind": "calibration",
        "file": "xtask/src/package_archives.rs",
        "old": '    run("cargo", VERIFIED_PACKAGE_ARGS)',
        "new": '    let _ = run("cargo", VERIFIED_PACKAGE_ARGS);\n    Ok(())',
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "pre_upload_verification_failure_prevents_any_publication must fail because verification failure is swallowed",
    },
    # --- Set 2: Oracle-weakness / blind-spot probes ---
    {
        "name": "ignore-pre-upload-checks-skip-variant",
        "kind": "oracle-probe",
        "file": "xtask/src/publish.rs",
        "old": """\
    if checks == PreUploadChecks::Run {
        verify()?;
    }""",
        "new": """\
    let _ = checks;
    verify()?;""",
        "command": ALL_XTASK_UNIT_TESTS_CMD,
        "expected_red": "a test exercising PreUploadChecks::Skip should fail when Skip still runs verify()",
    },
    {
        "name": "invert-skip-checks-mapping-in-run-publish-crates",
        "kind": "oracle-probe",
        "file": "xtask/src/publish.rs",
        "old": """\
        let pre_upload_checks = if options.skip_checks {
            PreUploadChecks::Skip
        } else {
            PreUploadChecks::Run
        };""",
        "new": """\
        let pre_upload_checks = if options.skip_checks {
            PreUploadChecks::Run
        } else {
            PreUploadChecks::Skip
        };""",
        "command": ALL_XTASK_UNIT_TESTS_CMD,
        "expected_red": "a test covering run_publish_crates --execute without --skip-checks should fail when mapping is inverted",
    },
    {
        "name": "add-no-verify-to-verified-package-args",
        "kind": "oracle-probe",
        "file": "xtask/src/release_crates.rs",
        "old": '    "--allow-dirty",',
        "new": '    "--allow-dirty",\n    "--no-verify",',
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "every_crate_without_dependencies_is_verified_before_any_upload should fail if --no-verify disables cargo package verification",
    },
    {
        "name": "drop-wesley-core-from-verified-package-args",
        "kind": "oracle-probe",
        "file": "xtask/src/release_crates.rs",
        "old": """\
    "wesley-cli-canon",
    "-p",
    "wesley-core",""",
        "new": '    "wesley-cli-canon",',
        "command": RELEASE_CRATES_TEST_CMD,
        "expected_red": "every_crate_without_dependencies_is_verified_before_any_upload would fail if it guarded wesley-core as well",
    },
    {
        "name": "swallow-publish-crate-error-in-sequence",
        "kind": "oracle-probe",
        "file": "xtask/src/publish.rs",
        "old": """\
    for publish_crate in PUBLISH_CRATES {
        publish(publish_crate)?;
    }""",
        "new": """\
    for publish_crate in PUBLISH_CRATES {
        let _ = publish(publish_crate);
    }""",
        "command": ALL_XTASK_UNIT_TESTS_CMD,
        "expected_red": "a publish-sequence test should fail if a crate upload error is swallowed and dependent crates still publish",
    },
    {
        "name": "publish-only-first-crate-in-sequence",
        "kind": "oracle-probe",
        "file": "xtask/src/publish.rs",
        "old": "    for publish_crate in PUBLISH_CRATES {",
        "new": "    for publish_crate in &PUBLISH_CRATES[..1] {",
        "command": ALL_XTASK_UNIT_TESTS_CMD,
        "expected_red": "a publish-sequence test should fail if execute_publish_sequence omits wesley-cli-canon and 5 other crates",
    },
]


def make_unified_diff(rel_path: str, old_text: str, new_text: str) -> str:
    import difflib

    diff = difflib.unified_diff(
        old_text.splitlines(keepends=True),
        new_text.splitlines(keepends=True),
        fromfile=f"a/{rel_path}",
        tofile=f"b/{rel_path}",
    )
    return "".join(diff)


def resolve_runner() -> Path:
    env_path = os.environ.get("RUN_MUTANT_PY")
    if env_path:
        return Path(env_path)
    return Path.home() / ".agents" / "skills" / "baker-street" / "scripts" / "run_mutant.py"


def main() -> int:
    runner = resolve_runner()
    if not runner.is_file():
        print("ERROR: run_mutant.py not found", file=sys.stderr)
        return 2

    MUTANTS_ROOT.mkdir(parents=True, exist_ok=True)
    PROBES_DIR.mkdir(parents=True, exist_ok=True)

    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(TARGET_DIR)

    results = []
    lines = []

    for spec in MUTANTS:
        name = spec["name"]
        case_dir = MUTANTS_ROOT / name
        out_dir = case_dir / "out"
        if out_dir.exists():
            # Keep idempotency clean only for fresh runs by failing loudly if reused
            print(f"ERROR: output directory already exists: {out_dir}", file=sys.stderr)
            return 2
        case_dir.mkdir(parents=True, exist_ok=True)

        src_file = REPO / spec["file"]
        original = src_file.read_text(encoding="utf-8")
        if spec["old"] not in original:
            print(f"ERROR: anchor not found for mutant {name} in {spec['file']}", file=sys.stderr)
            return 2
        mutated = original.replace(spec["old"], spec["new"], 1)
        patch_text = make_unified_diff(spec["file"], original, mutated)
        patch_bytes = patch_text.encode("utf-8")
        patch_sha = hashlib.sha256(patch_bytes).hexdigest()

        patch_path = case_dir / f"{name}.patch"
        patch_path.write_bytes(patch_bytes)

        record = {
            "name": name,
            "base_head": BASE_HEAD,
            "patch": {
                "path": patch_path.name,
                "sha256": patch_sha,
            },
            "command": spec["command"],
            "expected_red": spec["expected_red"],
        }
        record_path = case_dir / "mutant.json"
        record_path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")

        proc = subprocess.run(
            [
                sys.executable,
                str(runner),
                "--repo",
                str(REPO),
                "--mutant",
                str(record_path),
                "--out",
                str(out_dir),
                "--timeout",
                "120",
            ],
            env=env,
            capture_output=True,
            text=True,
        )

        res_file = out_dir / "result.json"
        if not res_file.is_file():
            entry = {
                "name": name,
                "kind": spec["kind"],
                "patch_sha256": patch_sha,
                "runner_exit": proc.returncode,
                "outcome": "RUNNER_ERROR",
                "stderr": proc.stderr.strip(),
            }
            results.append(entry)
            lines.append(f"{name} [{spec['kind']}]: RUNNER_ERROR (exit {proc.returncode}) {proc.stderr.strip()}")
            continue

        res = json.loads(res_file.read_text(encoding="utf-8"))
        stdout_text = (out_dir / res["stdout"]).read_text(encoding="utf-8", errors="replace") if res.get("stdout") else ""
        stderr_text = (out_dir / res["stderr"]).read_text(encoding="utf-8", errors="replace") if res.get("stderr") else ""

        # Extract concise failure lines from cargo test stdout
        failed_tests = [
            ln.strip()
            for ln in stdout_text.splitlines()
            if ln.strip().startswith("test ") and ln.strip().endswith("FAILED")
        ]
        panics = [
            ln.strip()
            for ln in stdout_text.splitlines()
            if "panicked at" in ln or "was not packaged" in ln or "verification failure must abort" in ln or "no crate may publish" in ln or "expected cargo package verification" in ln
        ]

        entry = {
            "name": name,
            "kind": spec["kind"],
            "patch_sha256": patch_sha,
            "outcome": res["outcome"],
            "exit_code": res["exit_code"],
            "elapsed_seconds": res["elapsed_seconds"],
            "failed_tests": failed_tests,
            "diagnostic_lines": panics[:6],
            "result_path": str(res_file),
            "stdout_path": str(out_dir / res["stdout"]) if res.get("stdout") else None,
            "stderr_path": str(out_dir / res["stderr"]) if res.get("stderr") else None,
        }
        results.append(entry)
        lines.append(
            f"{name} [{spec['kind']}]: outcome={res['outcome']} exit={res['exit_code']} "
            f"sha256={patch_sha[:12]} failed_tests={failed_tests}"
        )
        for d in panics[:4]:
            lines.append(f"    diag: {d}")

    summary_json = PROBES_DIR / "mutants-summary.json"
    summary_log = PROBES_DIR / "mutants-summary.log"
    summary_json.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    summary_log.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

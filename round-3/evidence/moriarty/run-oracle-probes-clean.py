#!/usr/bin/env python3
"""Clean re-run of oracle-probe mutants skipping the unrelated .git-dependent test in fair copies."""

from __future__ import annotations

import difflib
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

# Runs 82 of 83 xtask unit tests (all release_crates, publish, package_archives, etc.),
# skipping only the unrelated test that runs `git rev-parse HEAD^{tree}` (unavailable in git-archive fair copy).
XTASK_NON_GIT_UNIT_CMD = [
    "cargo",
    "test",
    "--locked",
    "--offline",
    "-p",
    "xtask",
    "--bin",
    "xtask",
    "--",
    "--skip",
    "node_retirement::tests::git_revision_exists_requires_commit_objects",
]

MUTANTS = [
    {
        "name": "ignore-pre-upload-checks-skip-variant",
        "file": "xtask/src/publish.rs",
        "old": """\
    if checks == PreUploadChecks::Run {
        verify()?;
    }""",
        "new": """\
    let _ = checks;
    verify()?;""",
        "expected_red": "a test exercising PreUploadChecks::Skip should fail when Skip still runs verify()",
    },
    {
        "name": "invert-skip-checks-mapping-in-run-publish-crates",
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
        "expected_red": "a test covering run_publish_crates --execute without --skip-checks should fail when mapping is inverted",
    },
    {
        "name": "swallow-publish-crate-error-in-sequence",
        "file": "xtask/src/publish.rs",
        "old": """\
    for publish_crate in PUBLISH_CRATES {
        publish(publish_crate)?;
    }""",
        "new": """\
    for publish_crate in PUBLISH_CRATES {
        let _ = publish(publish_crate);
    }""",
        "expected_red": "a publish-sequence test should fail if a crate upload error is swallowed and dependent crates still publish",
    },
    {
        "name": "publish-only-first-crate-in-sequence",
        "file": "xtask/src/publish.rs",
        "old": "    for publish_crate in PUBLISH_CRATES {",
        "new": "    for publish_crate in &PUBLISH_CRATES[..1] {",
        "expected_red": "a publish-sequence test should fail if execute_publish_sequence omits wesley-cli-canon and 5 other crates",
    },
    {
        "name": "drop-artifact-check-call-from-run-publish-crates",
        "file": "xtask/src/publish.rs",
        "old": """\
                // The release guard runs the strict preflight. Only run the artifact checks here.
                run_release_artifact_check()""",
        "new": """\
                // The release guard runs the strict preflight. Only run the artifact checks here.
                Ok(())""",
        "expected_red": "a test of run_publish_crates should fail if run_release_artifact_check() is removed from its verify closure",
    },
    {
        "name": "swallow-build-error-in-artifact-check",
        "file": "xtask/src/package_archives.rs",
        "old": '    run("cargo", &["build", "--release", "--bin", "wesley"])?;',
        "new": '    let _ = run("cargo", &["build", "--release", "--bin", "wesley"]);',
        "expected_red": "a test of run_release_artifact_check_with should fail if a release build failure is ignored",
    },
]


def make_unified_diff(rel_path: str, old_text: str, new_text: str) -> str:
    return "".join(
        difflib.unified_diff(
            old_text.splitlines(keepends=True),
            new_text.splitlines(keepends=True),
            fromfile=f"a/{rel_path}",
            tofile=f"b/{rel_path}",
        )
    )


def resolve_runner() -> Path:
    env_path = os.environ.get("RUN_MUTANT_PY")
    if env_path:
        return Path(env_path)
    return Path.home() / ".agents" / "skills" / "baker-street" / "scripts" / "run_mutant.py"


def main() -> int:
    runner = resolve_runner()
    MUTANTS_ROOT.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(TARGET_DIR)

    results = []
    lines = []
    for spec in MUTANTS:
        name = spec["name"]
        case_dir = MUTANTS_ROOT / name
        out_dir = case_dir / "out"
        if out_dir.exists():
            print(f"ERROR: exists: {out_dir}", file=sys.stderr)
            return 2
        case_dir.mkdir(parents=True, exist_ok=True)

        original = (REPO / spec["file"]).read_text(encoding="utf-8")
        assert spec["old"] in original, f"anchor missing for {name}"
        mutated = original.replace(spec["old"], spec["new"], 1)
        patch_bytes = make_unified_diff(spec["file"], original, mutated).encode("utf-8")
        patch_sha = hashlib.sha256(patch_bytes).hexdigest()

        patch_path = case_dir / f"{name}.patch"
        patch_path.write_bytes(patch_bytes)

        record = {
            "name": name,
            "base_head": BASE_HEAD,
            "patch": {"path": patch_path.name, "sha256": patch_sha},
            "command": XTASK_NON_GIT_UNIT_CMD,
            "expected_red": spec["expected_red"],
        }
        record_path = case_dir / "mutant.json"
        record_path.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")

        subprocess.run(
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
        res = json.loads((out_dir / "result.json").read_text(encoding="utf-8"))
        stdout_text = (out_dir / res["stdout"]).read_text(encoding="utf-8", errors="replace")
        summary_line = next(
            (ln.strip() for ln in stdout_text.splitlines() if ln.strip().startswith("test result:")),
            "",
        )
        entry = {
            "name": name,
            "patch_sha256": patch_sha,
            "outcome": res["outcome"],
            "exit_code": res["exit_code"],
            "elapsed_seconds": res["elapsed_seconds"],
            "test_result": summary_line,
            "result_path": str(out_dir / "result.json"),
        }
        results.append(entry)
        lines.append(f"{name}: outcome={res['outcome']} exit={res['exit_code']} sha256={patch_sha[:12]} {summary_line}")

    (PROBES_DIR / "oracle-probes-clean.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    (PROBES_DIR / "oracle-probes-clean.log").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

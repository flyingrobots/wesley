#!/usr/bin/env python3
"""Mechanical verification of release-set mirrors, cargo metadata DAG, and standards checks."""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path("$TMPDIR/…")
OUT_LOG = Path("$TMPDIR/…")

EXPECTED_ORDER = [
    "wesley-ir",
    "wesley-cli-canon",
    "wesley-core",
    "wesley-emit-codec",
    "wesley-emit-rust",
    "wesley-emit-typescript",
    "wesley-bin",
]


def main() -> int:
    report: list[str] = []
    def log(msg: str) -> None:
        report.append(msg)

    # 1. cargo metadata publishable crates and dependency DAG
    meta_proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
        cwd=REPO,
        capture_output=True,
        text=True,
        check=True,
    )
    meta = json.loads(meta_proc.stdout)
    ws_ids = set(meta["workspace_members"])
    ws_pkgs = {p["name"]: p for p in meta["packages"] if p["id"] in ws_ids}

    publishable = sorted(
        name for name, p in ws_pkgs.items() if p.get("publish") is None or len(p.get("publish")) > 0
    )
    unpublishable = sorted(
        name for name, p in ws_pkgs.items() if p.get("publish") == []
    )
    log(f"cargo metadata publishable workspace crates ({len(publishable)}): {publishable}")
    log(f"cargo metadata non-publishable workspace crates ({len(unpublishable)}): {unpublishable}")
    assert set(publishable) == set(EXPECTED_ORDER), f"Mismatch: {publishable} vs {EXPECTED_ORDER}"

    # Check versions & exact sibling pins
    root_pkg = json.loads((REPO / "package.json").read_text(encoding="utf-8"))
    root_ver = root_pkg["version"]
    log(f"root package.json version: {root_ver}")
    for name in EXPECTED_ORDER:
        pkg = ws_pkgs[name]
        assert pkg["version"] == root_ver, f"{name} version {pkg['version']} != {root_ver}"
        sib_deps = [d for d in pkg["dependencies"] if d["name"] in set(EXPECTED_ORDER)]
        for d in sib_deps:
            assert d["req"] == f"={root_ver}", f"{name} dep {d['name']} req={d['req']}"
            assert EXPECTED_ORDER.index(d["name"]) < EXPECTED_ORDER.index(name), (
                f"Order violation: {name} depends on {d['name']}"
            )
        log(f"  {name}@{pkg['version']} sibling deps (all kinds/targets): {[ (d['name'], d['kind'], d['target'], d['req']) for d in sib_deps ]}")

    # 2. Check xtask/src/release_crates.rs
    rc_src = (REPO / "xtask/src/release_crates.rs").read_text(encoding="utf-8")
    rc_names = re.findall(r'name:\s*"([^"]+)"', rc_src)
    log(f"release_crates.rs PUBLISH_CRATES ({len(rc_names)}): {rc_names}")
    assert rc_names == EXPECTED_ORDER, f"PUBLISH_CRATES mismatch: {rc_names}"

    # 3. Check .github/workflows/release-crates.yml
    wf_src = (REPO / ".github/workflows/release-crates.yml").read_text(encoding="utf-8")
    m = re.search(r"for crate in ([^;]+);", wf_src)
    assert m, "crate loop not found in release-crates.yml"
    wf_crates = m.group(1).split()
    log(f"release-crates.yml visibility loop ({len(wf_crates)}): {wf_crates}")
    assert wf_crates == EXPECTED_ORDER, f"workflow loop mismatch: {wf_crates}"

    # 4. Check .continuum/release.yml
    cont_src = (REPO / ".continuum/release.yml").read_text(encoding="utf-8")
    vs_block = cont_src.split("version_sources:")[1].split("docs:")[0]
    vs_entries = re.findall(r"-\s+path:\s*(\S+)\n\s+name:\s*(\S+)\n(?:\s+.*\n)*?\s+published:\s*(true|false)", vs_block)
    vs_published = [name for _, name, pub in vs_entries if pub == "true"]
    log(f".continuum/release.yml version_sources published ({len(vs_published)}): {vs_published}")
    assert vs_published[0] == "wesley-core", "wesley-core must remain primary (first) version source"
    assert set(vs_published) == set(EXPECTED_ORDER), f"version_sources mismatch: {vs_published}"

    pub_block = cont_src.split("registries:")[1].split("issue_model:")[0]
    pub_pkgs = re.findall(r"^\s*-\s+(wesley-\S+)$", pub_block, flags=re.MULTILINE)
    log(f".continuum/release.yml publish packages ({len(pub_pkgs)}): {pub_pkgs}")
    assert pub_pkgs == EXPECTED_ORDER, f".continuum packages mismatch: {pub_pkgs}"
    verify_match = re.search(r"verify:\s*(.+)", pub_block)
    assert verify_match, "verify line not found in .continuum/release.yml"
    verify_cmd = verify_match.group(1).strip()
    log(f".continuum/release.yml verify: {verify_cmd}")
    assert "--registry crates-io" in verify_cmd, "missing --registry crates-io in .continuum/release.yml"

    # 5. Check RELEASE.md
    rel_src = (REPO / "RELEASE.md").read_text(encoding="utf-8")
    six_hits = re.findall(r"\bsix\b", rel_src, flags=re.IGNORECASE)
    log(f"RELEASE.md occurrences of 'six': {six_hits}")
    assert not six_hits, f"Stale 'six' in RELEASE.md: {six_hits}"
    m_rel = re.search(r"for crate in ([^;]+);", rel_src)
    assert m_rel, "crate loop not found in RELEASE.md"
    rel_crates = m_rel.group(1).split()
    log(f"RELEASE.md verify loop ({len(rel_crates)}): {rel_crates}")
    assert rel_crates == EXPECTED_ORDER, f"RELEASE.md loop mismatch: {rel_crates}"
    line39 = rel_src.splitlines()[38]
    log(f"RELEASE.md line 39: {line39}")
    for c in ("wesley-ir", "wesley-cli-canon", "wesley-core"):
        assert c in line39, f"RELEASE.md line 39 missing {c}"

    # 6. Check crates/wesley-cli-canon/Cargo.toml
    canon_toml = (REPO / "crates/wesley-cli-canon/Cargo.toml").read_text(encoding="utf-8")
    assert 'documentation = "https://docs.rs/wesley-cli-canon"' in canon_toml
    assert 'exclude = ["tests/repository_schema.rs"]' in canon_toml
    log("crates/wesley-cli-canon/Cargo.toml documentation and exclude verified")

    # 7. Check docs/README.md and docs/architecture.md
    docs_readme = (REPO / "docs/README.md").read_text(encoding="utf-8")
    for c in EXPECTED_ORDER:
        assert f"../crates/{c}/README.md" in docs_readme, f"docs/README.md missing {c}"
        assert (REPO / "crates" / c / "README.md").is_file(), f"missing README for {c}"
    log("docs/README.md links all 7 crate READMEs and all exist")

    arch = (REPO / "docs/architecture.md").read_text(encoding="utf-8")
    assert "seven publishable Rust crates" in arch
    for c in EXPECTED_ORDER:
        assert f"| `{c}`" in arch, f"docs/architecture.md table missing {c}"
    log("docs/architecture.md mentions seven publishable crates and lists all 7 in Table 1")

    # 8. Check boolean parameters in touched xtask/src/publish.rs and xtask/src/package_archives.rs
    for rel in ("xtask/src/publish.rs", "xtask/src/package_archives.rs", "xtask/src/release_crates.rs"):
        src = (REPO / rel).read_text(encoding="utf-8")
        bool_fns = re.findall(r"fn\s+(\w+)\s*(?:<[^>]*>)?\s*\([^)]*:\s*bool[^)]*\)", src)
        log(f"boolean-parameter functions in {rel}: {bool_fns}")

    # 9. Check PreUploadChecks::Skip references in xtask/src
    skip_refs = []
    for p in sorted((REPO / "xtask/src").rglob("*.rs")):
        for idx, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            if "PreUploadChecks" in line or "skip_checks" in line or "--skip-checks" in line:
                skip_refs.append(f"{p.relative_to(REPO)}:{idx}: {line.strip()}")
    log("PreUploadChecks / skip_checks references in xtask/src:")
    for r in skip_refs:
        log(f"  {r}")

    OUT_LOG.write_text("\n".join(report) + "\n", encoding="utf-8")
    print("\n".join(report))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

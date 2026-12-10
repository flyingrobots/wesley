<!-- case-input-sha256: dbbdfb37c57d1a6ed7dea332953988ed7da658b354fe085ea684f0da00147c16 -->

# Case wesley-pr1114-r2

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "The next release publishes seven crates in dependency order with wesley-cli-canon included.",
    "No release check or workflow is left listing six crates: every place that enumerates or verifies the published crates agrees (xtask release_crates.rs and its callers, release-prep-guard, release-check, package-crates, release-guard, .github/workflows/release-crates.yml and release-autotag.yml, .continuum/release.yml, RELEASE.md, docs, and any others found).",
    "The publish order respects every published crate's dependencies.",
    "crates/wesley-cli-canon would package and publish cleanly (metadata, README, packaged files, builds from the packaged tarball).",
    "RELEASE.md and docs match the implemented behavior.",
    "Tests execute behavior; no string-search tests (repository AGENTS.md).",
    "The PR description's claims are accurate, including its claims about RED/GREEN of the added tests and about the .continuum/release.yml changes."
  ],
  "audience": [
    "PR author and maintainer of flyingrobots/wesley",
    "whoever cuts the next release (crates.io publication is irreversible)",
    "crates.io consumers of wesley-cli-canon"
  ],
  "author_overlap": "The front office did not author the PR. The PR author's session may share the same human principal.",
  "authorized_actions": [
    "Read the repository and the GitHub PR/issue (gh read-only)",
    "Build, package (cargo package --no-verify or with verify, offline/local only; NEVER cargo publish) and run tests in the assigned scratch worktree",
    "Write probe files and reports in the assigned write directory and in the assigned scratch worktree",
    "NO pushes, commits to GitHub, comments, or GitHub writes; NO edits to ~/git/wesley"
  ],
  "authorized_tools": [
    "git (read-only on the main checkout)",
    "gh (read-only)",
    "cargo/rustc",
    "shell utilities",
    "python3.12 at ~/.local/bin/python3.12 for scripts"
  ],
  "budget": "About 40 minutes of investigation per role; bounded cargo runs (cargo package/--list, xtask tests, targeted). Stop when the role's material questions are answered.",
  "capabilities": "Fresh subagent contexts via Agent tool: available. Same-agent continuation via SendMessage: available. Separate git worktrees: available. Bounded execution: cargo with timeouts. Remote: gh authenticated (read for investigators).",
  "case_id": "wesley-pr1114-r2",
  "evidence_locations": {
    "base_worktree": "$TMPDIR/… (detached at 4a9b8a91c79142d504bec45305dccf5e326c4072)",
    "head_worktree_readonly_for_holmes_watson": "$TMPDIR/… (detached at eb3bc1bea1608368db1290c13c35f97c26ad247f)",
    "issue": "https://github.com/flyingrobots/wesley/issues/1112",
    "moriarty_scratch_worktree": "$TMPDIR/… (detached at head; Moriarty may modify it)",
    "pr": "https://github.com/flyingrobots/wesley/pull/1114",
    "pr_body": "$TMPDIR/…",
    "round_1_case": "$TMPDIR/…"
  },
  "execution": "Local macOS host, no sandbox beyond separate git worktrees; network available (cargo may fetch crates). No credentials needed; do not use or inspect any registry token; never run cargo publish. Never rm -rf a path built from a shell variable. Bound each cargo run. Use a private CARGO_TARGET_DIR under your own write directory for every cargo run (stale shared builds have misled other reviews); never share target dirs.",
  "phase": "decision check / issue",
  "plain": true,
  "prior_case": {
    "case_id": "wesley-pr1114-r1",
    "reviewed_head": "96ccff0c03d7930917d3b3f90025a2e513154fbf"
  },
  "requested_decision": "Merge gate: at the sealed head, does the release pipeline publish seven crates in dependency order with wesley-cli-canon included, with nothing left listing six, and would wesley-cli-canon package and publish cleanly? (READY / CHANGES_REQUIRED / INVESTIGATION_REQUIRED / BLOCKED)",
  "review_basis": {
    "from_head": "96ccff0c03d7930917d3b3f90025a2e513154fbf",
    "method": "DELTA_ANCESTOR",
    "to_head": "eb3bc1bea1608368db1290c13c35f97c26ad247f"
  },
  "review_series": "github:flyingrobots/wesley/pull/1114",
  "round": 2,
  "scope": "The PR diff and every place in the repository that enumerates, orders, packages, verifies or documents the published crates; the packaging and publishability of crates/wesley-cli-canon; the added tests; CHANGELOG, RELEASE.md and docs claims; the PR description. Excluded: actually publishing, tagging or bumping versions.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "commits": [
      "3a10779e chore: start release-set change for wesley-cli-canon",
      "95cd8b3c release: add wesley-cli-canon to the published crate set",
      "da6d213a chore(release): list wesley-ir in the continuum release config",
      "96ccff0c chore(release): keep wesley-core the primary version source",
      "31cff2c0 release: verify cli-canon before upload, derive crate order from manifests",
      "eb3bc1be style: format release_crates tests"
    ],
    "dirty_inputs": "NONE: detached worktrees at the sealed commits",
    "head": "eb3bc1bea1608368db1290c13c35f97c26ad247f",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "pr_body_snapshot": "not re-snapshotted for round 2 beyond the round 1 snapshot",
    "repository": "github.com/flyingrobots/wesley",
    "toolchain": "rustc 1.100.1 (20ddd0171 2026-11-25) Homebrew, macOS Darwin 25.6.0 aarch64"
  },
  "separation": "Each initial investigator runs in its own fresh context with its own write directory. Worktrees share Git metadata. Holmes and Watson share the read-only head worktree.",
  "target": "GitHub pull request flyingrobots/wesley#1114 'release: add wesley-cli-canon to the published crate set' (refs #1112). Draft PR. Round 2 after author changes. Diff base...head touches .continuum/release.yml, .github/workflows/release-crates.yml, CHANGELOG.md, RELEASE.md, crates/wesley-cli-canon/Cargo.toml, docs/architecture.md, xtask/src/release_crates.rs, xtask/src/release_crates/tests.rs.",
  "tier": "focused",
  "tier_reason": "Assigned focused; delta basis.",
  "timestamp": "2026-12-09T20:30:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 8
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-7",
  "F-8"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Repaired.",
    "disclosure": "UNDISCLOSED",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "impact": "No active obligation; wording is relative to the next release and goes stale after it (informational).",
    "intentionality": "NO",
    "mechanism": "REPAIRED at eb3bc1be (round 1: RELEASE.md token guidance). Line 68 now says a crate first publication creates it, the next release creates wesley-cli-canon and wesley-bin and updates the other five, so the token needs both permissions. crates.io: those two 404, the other five 200 (retrieved 2026-12-10T03:18Z).",
    "origin": "INTRODUCED, repaired",
    "severity": "MODERATE",
    "sources": [
      "repo:RELEASE.md#L68@eb3bc1bea1608368db1290c13c35f97c26ad247f",
      "evidence/holmes/HOLMES.md H-C-1..H-C-3",
      "evidence/blind/BLIND_PASS.md B-C-11"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Repaired.",
    "disclosure": "UNDISCLOSED",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "impact": "No active obligation.",
    "intentionality": "NO",
    "mechanism": "REPAIRED at eb3bc1be (round 1: cli-canon first built only after wesley-ir upload). wesley-cli-canon is in VERIFIED_PACKAGE_ARGS; cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty exits 0 (Holmes, Moriarty, blind). The RELEASE.md line 39 half is carried by F-7.",
    "origin": "EXPOSED, repaired",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-C-5..H-C-7",
      "evidence/moriarty/MORIARTY.md M-A-5",
      "evidence/blind/BLIND_PASS.md B-C-7"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Publishing is unaffected; criterion 4 (package and publish cleanly) holds. Tracked in #1120.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "trigger: a packager runs cargo test on registry source -> compile error; docs.rs example refers to a repository path.",
    "intentionality": "NO",
    "mechanism": "cli-canon packaged tests and lib.rs doc example include_str! files outside the crate; cargo test and the doctest fail from the tarball; publish, package verify and cargo doc succeed. README names out-of-package paths. Unchanged; tracked as flyingrobots/wesley#1120.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-C-13",
      "evidence/blind/BLIND_PASS.md B-F-4, B-F-5",
      "evidence/moriarty/MORIARTY.md M-A-9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "No in-repo consumer; list and order are correct.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "trigger: an external tool runs the command from a checkout -> reports published when not (UNKNOWN consumer).",
    "intentionality": "NO",
    "mechanism": "Residue of round 1 F-4: the .continuum/release.yml order now matches xtask (repaired). Its verify line `cargo info {package}@{version}` still lacks --registry crates-io, which RELEASE.md says is needed inside a checkout. Pre-existing; no in-repo consumer.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-C-9",
      "evidence/blind/BLIND_PASS.md B-F-7"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Repaired.",
    "disclosure": "UNDISCLOSED",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "No active obligation.",
    "intentionality": "NO",
    "mechanism": "REPAIRED at eb3bc1be (round 1: docs/README.md omitted cli-canon). The line now links all seven crate READMEs.",
    "origin": "EXPOSED, repaired",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-C-4",
      "evidence/watson/WATSON_FIRST.md"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Order is correct today and checked against real manifests for the common forms; does not defeat criterion 3 today.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "trigger: such a dependency is added -> tests pass, the dry run in publish.rs stops the out-of-order crate before its own upload, but earlier crates are already uploaded: a partial release and a burned version. Severity by impact if triggered (blind MODERATE; Holmes and Moriarty LOW); prevalence none today.",
    "intentionality": "NO",
    "mechanism": "Residue of round 1 F-6: the ordering tests now read the real manifests and kill both round 1 survivors, but the reader scans only top-level dependencies, build-dependencies and dev-dependencies by key. A sibling dependency in a [target.*] table or under a renamed key (package = \"...\") passes all tests. release_manifests.rs already has a reader for both forms. No such dependency exists today.",
    "origin": "INTRODUCED (test scope)",
    "severity": "MODERATE",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-1",
      "evidence/moriarty/MORIARTY.md M-F-1",
      "evidence/blind/BLIND_PASS.md B-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Acceptance criterion 5; corroborated by four independent readers.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-7",
    "impact": "trigger: release operator reads line 39 -> believes cli-canon is not verified before the first upload and may add manual checks or misjudge where a failure would show; violates acceptance criterion 5 (RELEASE.md matches implemented behavior).",
    "intentionality": "NO",
    "mechanism": "RELEASE.md line 39 still says release-check packages and builds wesley-ir and wesley-core together and verifies before either is on crates.io. At head VERIFIED_PACKAGE_ARGS packages wesley-ir, wesley-cli-canon and wesley-core. The author changed the behavior in 31cff2c0 and did not update line 39.",
    "origin": "INTRODUCED (round 2 commit changed behavior)",
    "severity": "LOW",
    "sources": [
      "repo:RELEASE.md#L39@eb3bc1bea1608368db1290c13c35f97c26ad247f",
      "repo:xtask/src/release_crates.rs#L3-L13@eb3bc1bea1608368db1290c13c35f97c26ad247f",
      "evidence/holmes/HOLMES.md H-F-3",
      "evidence/moriarty/MORIARTY.md M-F-2",
      "evidence/blind/BLIND_PASS.md B-F-1",
      "evidence/watson/WATSON_FIRST.md W2-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "REPORTED",
      "SOURCE"
    ],
    "decision_relevance": "Acceptance criterion 7.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-8",
    "impact": "trigger: a maintainer reviews or merges from the PR body -> sees two tests and one RED/GREEN account while four tests and a package-verification change merge; violates acceptance criterion 7.",
    "intentionality": "NO",
    "mechanism": "The PR description is stale against head: it lists two tests from commit 95cd8b3c and says the ordering test passed before and after; head has four tests, the ordering test was renamed and now reads manifests, and the body omits the VERIFIED_PACKAGE_ARGS change, the RELEASE.md token rewrite, the docs/README.md link, and issue #1120. Also omitted: the .continuum package reorder (31cff2c0), CHANGELOG.md and the documentation field in the wesley-cli-canon Cargo.toml. The body sentence about keeping wesley-core first (version_sources) remains true.",
    "origin": "INTRODUCED (round 2 commits)",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-5",
      "evidence/blind/BLIND_PASS.md B-F-2",
      "gh pr view 1114 body at head eb3bc1be",
      "evidence/checker/pr-1114-live-body.md (sha256 eeaa0bcd7e7aee9ac16840d3cf24914cd05e929c3b143d910923f2cb0534594e), live body unchanged since round 1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Current args are correct; no criterion fails.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "impact": "trigger: later edit drops core or adds --no-verify -> pre-upload verification weakens silently.",
    "intentionality": "NO",
    "mechanism": "The test every_crate_without_dependencies_is_verified_before_any_upload checks only crates with no declared dependencies: removing wesley-core from VERIFIED_PACKAGE_ARGS and adding --no-verify both survive. Core and the flag are correct today.",
    "origin": "INTRODUCED (test scope)",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-2/H-C-8",
      "evidence/moriarty/MORIARTY.md M-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "No publishable member is missing at head.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "impact": "trigger: a future publishable crate is left out of the list -> silently unreleased.",
    "intentionality": "NO",
    "mechanism": "Nothing ties PUBLISH_CRATES to the workspace members that are publishable; removing wesley-bin from the list is caught only incidentally by manifest tests. This is the defect class of #1112.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "evidence/blind/BLIND_PASS.md B-F-6, B-A-7"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RL-1",
    "ruling": "F-1, F-2, F-5 repaired and verified at eb3bc1be by Holmes, Moriarty and the blind pass (marked WITHDRAWN as repaired; no active obligation). F-3 unchanged, tracked #1120. F-4 and F-6 narrowed to residues, both FOLLOW_UP. F-2 doc half became F-7.",
    "subject": "Prior findings at candidate"
  },
  {
    "id": "RL-2",
    "ruling": "Blind pass MODERATE, Holmes and Moriarty LOW. Recorded MODERATE by impact if triggered (partial irreversible publish), FOLLOW_UP because it fails the adverse-consequence rule today (no recorded contract is violated; order is correct and checked against manifests for the forms in use). MODERATE does not prevent READY.",
    "subject": "F-6 severity"
  },
  {
    "id": "RL-3",
    "ruling": "F-7 (criterion 5) and F-8 (criterion 7) each name a reader, a wrong action, and a violated criterion, and are corroborated by multiple readers; both REQUIRED_REPAIR. Path to READY: R-6 (DOC, F-7, RELEASE.md line 39 per W-R-1) and R-7 (PR_BODY, F-8 per W-R-2).",
    "subject": "Required repairs"
  },
  {
    "id": "RL-4",
    "ruling": "Fresh blind pass (combined Holmes and Moriarty brief, single agent) ran on head with no prior findings or comments and independently found F-7, F-8, F-6 residue, F-3 and F-10; it found nothing new that blocks beyond the two required repairs.",
    "subject": "Blind pass"
  },
  {
    "id": "RL-5",
    "ruling": "Cargo publish verification compiles the library only; packaged tests failing to compile is the existing project practice and tracked in #1120; criterion 4 (package and publish cleanly) holds. Carried forward from round 1 RL-4.",
    "subject": "F-3 against criterion 4"
  },
  {
    "id": "RL-6",
    "ruling": "The new tests read Cargo.toml structurally as TOML and assert over PUBLISH_CRATES data; they are not string searches of documentation, workflow or source text, so criterion 6 holds.",
    "subject": "Criterion 6"
  },
  {
    "id": "RL-7",
    "ruling": "F-1, F-2, F-5 are recorded as REPAIRED events in the findings ledger.",
    "subject": "Ledger events"
  }
]
```

## Path to READY

```json
[
  "F-7",
  "F-8"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-6",
  "F-9",
  "F-10"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "note": "Survivors: target-specific dependency, renamed dependency, wesley-core dropped from verified args, --no-verify, remove-bin-entry; promote with the F-6, F-9, F-10 follow-ups. PROPOSED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "note": "Killed mutants, control mutant, packaging and crates.io lookups. The first mutant passes of Holmes and Moriarty (shared target dir, stale test binaries) and the blind rerun with a leftover lockfile hunk are archived faulty probes with corrections in their reports."
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "All places enumerating the published crates; delta hunks; every prior finding rechecked; xtask tests, fmt, clippy; multi-package cargo package; mutation trials; fresh blind pass",
    "status": "examined"
  },
  {
    "area": "preflight, release-check end to end, cargo publish --dry-run, workflow execution, MSRV and Linux packaging, token scopes, external Continuum tools, bumped-version run",
    "status": "NOT examined"
  }
]
```

## Notes

```json
"Review basis DELTA_ANCESTOR from 96ccff0c03d7930917d3b3f90025a2e513154fbf to eb3bc1bea1608368db1290c13c35f97c26ad247f. Holmes, Moriarty, Watson and the blind pass ran in separate fresh contexts; Watson in round 2 was a fresh context, not the round 1 author; recall was a continuation of that context. Round 2 Watson, Holmes, Moriarty were finding-aware; the blind pass was not. Repair wording is in evidence/watson/WATSON_REPAIRS.md. PR body round 2 snapshot not saved (Holmes saved pr-1114.json). Decision check FRESH_AGENT, issued with errata E-1 applied as wording and record corrections; no finding, severity, disposition or decision changed."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

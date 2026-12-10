<!-- case-input-sha256: 95e953f8a28ef47616d5dc00f7d9dc99f822081b94807b8bf11611da82d1bf07 -->

# Case wesley-pr1114-r1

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
  "case_id": "wesley-pr1114-r1",
  "evidence_locations": {
    "base_worktree": "$TMPDIR/… (detached at 4a9b8a91c79142d504bec45305dccf5e326c4072)",
    "head_worktree_readonly_for_holmes_watson": "$TMPDIR/… (detached at 96ccff0c03d7930917d3b3f90025a2e513154fbf)",
    "issue": "https://github.com/flyingrobots/wesley/issues/1112",
    "moriarty_scratch_worktree": "$TMPDIR/… (detached at head; Moriarty may modify it for probes)",
    "pr": "https://github.com/flyingrobots/wesley/pull/1114",
    "pr_body": "$TMPDIR/…"
  },
  "execution": "Local macOS host, no sandbox beyond separate git worktrees; network available (cargo may fetch crates). No credentials needed; do not use or inspect any registry token; never run cargo publish. Never rm -rf a path built from a shell variable. Bound each cargo run.",
  "phase": "decision check / issue",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Merge gate: at the sealed head, does the release pipeline publish seven crates in dependency order with wesley-cli-canon included, with nothing left listing six, and would wesley-cli-canon package and publish cleanly? (READY / CHANGES_REQUIRED / INVESTIGATION_REQUIRED / BLOCKED)",
  "review_series": "github:flyingrobots/wesley/pull/1114",
  "round": 1,
  "scope": "The PR diff and every place in the repository that enumerates, orders, packages, verifies or documents the published crates; the packaging and publishability of crates/wesley-cli-canon; the added tests; CHANGELOG, RELEASE.md and docs claims; the PR description. Excluded: actually publishing, tagging or bumping versions.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "commits": [
      "3a10779e chore: start release-set change for wesley-cli-canon",
      "95cd8b3c release: add wesley-cli-canon to the published crate set",
      "da6d213a chore(release): list wesley-ir in the continuum release config",
      "96ccff0c chore(release): keep wesley-core the primary version source"
    ],
    "dirty_inputs": "NONE: detached worktrees at the sealed commits",
    "head": "96ccff0c03d7930917d3b3f90025a2e513154fbf",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "pr_body_snapshot": "evidence/front_office/pr-body.md (sha256 56d13584380467ac0ace5cc4e76698d6ded0f9d62b707d49327b06260781ebda, retrieved 2026-12-09)",
    "repository": "github.com/flyingrobots/wesley",
    "toolchain": "rustc 1.100.1 (20ddd0171 2026-11-25) Homebrew, macOS Darwin 25.6.0 aarch64"
  },
  "separation": "Each initial investigator runs in its own fresh context with its own write directory. Worktrees share Git metadata. Holmes and Watson share the read-only head worktree.",
  "target": "GitHub pull request flyingrobots/wesley#1114 'release: add wesley-cli-canon to the published crate set' (refs #1112). Draft PR. Diff base...head touches .continuum/release.yml, .github/workflows/release-crates.yml, CHANGELOG.md, RELEASE.md, crates/wesley-cli-canon/Cargo.toml, docs/architecture.md, xtask/src/release_crates.rs, xtask/src/release_crates/tests.rs.",
  "tier": "focused",
  "tier_reason": "Assigned focused. Changes the list of crates published to crates.io (irreversible), so reviewers must check every consumer of that list and the package contents; the tier is kept at focused as assigned.",
  "timestamp": "2026-12-09T19:00:00Z",
  "write_directory": "$TMPDIR/… (role-specific)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 1
- LOW: 5
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-5"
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
    "decision_relevance": "Acceptance criterion: RELEASE.md and docs match; names an audience (release operator) that would take a wrong action.",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "trigger: operator provisions the token from RELEASE.md (update-only) -> next release job uploads wesley-ir then crates.io refuses to create wesley-cli-canon -> release stops half-published after an irreversible upload; recovery (fix token, re-run) is documented. Severity MODERATE: bounded, recoverable, but irreversible partial publish. Holmes graded LOW, Moriarty MODERATE; ruled MODERATE. Prevalence: the same failure happened on the previous release (run 47142408031, attempt 1).",
    "intentionality": "NO",
    "mechanism": "RELEASE.md line 68 says only the first run publishing wesley-ir needs a token that can create a crate, and that later releases need update permission for all seven crates. wesley-ir and wesley-core already exist on crates.io; wesley-cli-canon and wesley-bin return 404, so the next release must create them. The PR changed the sentence from six to seven and kept the stale clause.",
    "origin": "INTRODUCED for wesley-cli-canon (PR edited the sentence); wesley-bin part pre-existing",
    "severity": "MODERATE",
    "sources": [
      "repo:RELEASE.md#L68@96ccff0c03d7930917d3b3f90025a2e513154fbf",
      "evidence/holmes/HOLMES.md H-F-1",
      "evidence/moriarty/MORIARTY.md M-F-2",
      "evidence/watson/WATSON_FIRST.md W-F-1",
      "crates.io API lookups 2026-12-09 (front office curl: wesley-ir 200, wesley-core 200, wesley-cli-canon 404, wesley-bin 404)",
      "evidence/checker/DECISION_CHECK.md item 1 (crates.io lookups for all seven crates, 2026-12-10T02:58Z)",
      "evidence/checker/run-47142408031-attempt1-failed.log (v0.4.0-alpha.2 publish failed once with 403 token lacks permissions when wesley-ir was a new crate)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not defeat the criterion today: crate packages cleanly (H-C-6).",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "trigger: later breakage of cli-canon packaging -> release stops after wesley-ir upload.",
    "intentionality": "NO",
    "mechanism": "wesley-cli-canon is not in VERIFIED_PACKAGE_ARGS, so its tarball is first built by the publish dry-run inside the execute loop, after wesley-ir is uploaded; RELEASE.md line 39 does not say so. It packages and builds today.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-2",
      "evidence/moriarty/MORIARTY.md M-A-7",
      "evidence/watson/WATSON_FIRST.md W-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Publishing is unaffected; criterion is \"package and publish cleanly\".",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "trigger: downstream packager runs cargo test on the registry source -> compile error.",
    "intentionality": "NO",
    "mechanism": "cli-canon tests and the lib.rs doc example include_str! files outside the crate (../../../test, ../../../schemas); cargo test and doctest fail from the packaged tarball. Publish, cargo package verify and cargo doc succeed. README names out-of-package paths. Same pattern exists in other published crates.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-C-8/H-F-3",
      "evidence/moriarty/MORIARTY.md M-A-4",
      "evidence/watson/WATSON_FIRST.md W-F-5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "No in-repo consumer; set is complete (seven names).",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "trigger: an external tool consumes the order -> UNKNOWN.",
    "intentionality": "NO",
    "mechanism": ".continuum/release.yml publish.packages lists wesley-cli-canon before wesley-ir, unlike xtask/RELEASE.md/workflow (still a valid dependency order; the commit message says dependency order). Its verify line lacks --registry crates-io (pre-existing). No in-repo code reads the file.",
    "origin": "INTRODUCED (order); PRE_EXISTING (flag)",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-4",
      "evidence/moriarty/MORIARTY.md M-A-5",
      "evidence/watson/WATSON_FIRST.md W-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Acceptance criterion 2 names docs and every place that enumerates the published crates; docs/README.md line 17 enumerates exactly the six previously published crates (checker item 2/F-5). Ruled required after the decision check.",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-5",
    "impact": "trigger: reader uses docs/README.md to find the library crates -> wesley-cli-canon is missing from a docs list of the published crates; violates acceptance criterion 2 (docs agree).",
    "intentionality": "NO",
    "mechanism": "docs/README.md line 17 lists crate READMEs for six library crates and omits wesley-cli-canon. README.md \"all six crates\" describes the already published 0.4.0-alpha.2 and is historically accurate.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-5",
      "evidence/watson/WATSON_FIRST.md W-F-4",
      "repo:docs/README.md#L17@96ccff0c03d7930917d3b3f90025a2e513154fbf"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Order is correct today (H-C-2).",
    "disclosure": "UNDISCLOSED to maintainers in PR body",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "trigger: future manifest change not mirrored in the table -> order error found only at publish.",
    "intentionality": "NO",
    "mechanism": "The new ordering test compares PUBLISH_CRATES only with its own hand-written dependencies table; mutants that drop an edge or add an undeclared manifest dependency survive. The table matches cargo metadata today. Tests are behavioral, not string-search.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-6/H-C-10",
      "evidence/moriarty/MORIARTY.md M-F-1/M-A-2"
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
    "ruling": "Holmes LOW vs Moriarty MODERATE (Watson: no grade). Ruled MODERATE: the failure follows an irreversible upload and crates.io publication cannot be undone; bounded and recoverable so not HIGH.",
    "subject": "F-1 severity"
  },
  {
    "id": "RL-2",
    "ruling": "Seven crates in dependency order with cli-canon: SUPPORTED (H-C-1..H-C-5, M-A-1, M-A-3). Nothing lists six: SUPPORTED within the release machinery (README six is historical). Package cleanly: SUPPORTED for publish. PR RED/GREEN claims reproduced (H-C-9, H-C-10). Tests are behavioral. Only the RELEASE.md token paragraph fails (F-1). SUPERSEDED in part by RL-3: F-5 is also a required repair; the path to READY is F-1 and F-5.",
    "subject": "Acceptance criteria"
  },
  {
    "id": "RL-3",
    "ruling": "Checker FAILED F-5 as FOLLOW_UP: acceptance criterion 2 names docs and every enumerating place. Adjudicated REQUIRED_REPAIR. Path to READY: R-1 (DOC, F-1: RELEASE.md line 68 per W-R-1) and R-5 (DOC, F-5: link wesley-cli-canon README in docs/README.md line 17 per W-R-5).",
    "subject": "F-5 disposition"
  },
  {
    "id": "RL-4",
    "ruling": "Cargo publish verification compiles the library only; packaged tests failing to compile is project-wide practice (five other crates) and does not make the package unclean for publishing.",
    "subject": "F-3 vs criterion 4"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-5"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-3",
  "F-4",
  "F-6"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "note": "Surviving mutants core-before-ir-with-edge-dropped and cli-canon-gains-undeclared-core-dependency: promote with F-6 repair; PROPOSED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "note": "Killed mutants, control mutant, package and crates.io lookups: calibration/evidence only."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-3",
    "note": "Packaged-tarball test failures (F-3), only if maintainers want packaged tests to pass; otherwise ARCHIVE."
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "release-guard, release-prep-guard, package-crates, publish-crates, docs-check, workflow loop, continuum, RELEASE.md, architecture.md",
    "status": "examined, seven crates"
  },
  {
    "area": "preflight, release-check end to end, cargo publish --dry-run, workflow execution, workflow 30-minute timeout, external Continuum tools, token scope",
    "status": "NOT examined: preflight, release-check end to end, cargo publish --dry-run, workflow execution, external Continuum tools, token scope (a past 403 is on record). Publish timeout examined by checker: past jobs 6-7 minutes against a 30-minute limit."
  }
]
```

## Notes

```json
"Repair R-1 (DOC, F-1), proposed wording from Watson W-R-1: replace the two sentences at RELEASE.md line 68 about the first run and subsequent releases with text saying a crate's first publication creates it so the token must be allowed to publish new crates; the next release creates wesley-cli-canon and wesley-bin (not on crates.io yet); existing crates need update permission only; publishing is irreversible and in order, so a refused creation leaves earlier crates published. Full wording in evidence/watson/WATSON_REPAIRS.md. Reviewer basis for investigators: FRESH_AGENT contexts, no prior exposure to each other. Not examined: see coverage matrix. Watson recall was a continuation of the same context. Decision check by a fresh agent: decision value holds; F-5 ruled required; path to READY restated with repair IDs R-1 and R-5. Reviewer basis: decision check FRESH_AGENT; the recheck of the revised edition was SEQUENTIAL_SELF_CHECK (the same checker context rechecked its own proposed edits)."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

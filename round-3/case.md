<!-- case-input-sha256: 23b1a81eef10087d0dbe617c5057e7848d19259d6700274b50af5209f26d8358 -->

# Case wesley-pr1130-r6

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #1120 Outcome, Acceptance, Test plan, Definition of Done.",
    "Issue #1131 Outcome, Scope, Acceptance, Test plan (edges and known failure modes), Docs and changelog, Definition of Done.",
    "AGENTS.md, docs/rust-standard.md and docs/testing-standard.md, binding on new code from its first commit.",
    "Claims in the PR body, CHANGELOG.md, docs/ci.md and the crate README are true of the head."
  ],
  "audience": [
    "repository maintainer deciding the merge",
    "contributor running cargo xtask preflight",
    "release operator packaging wesley-cli-canon",
    "downstream consumer testing the .crate archive",
    "contributor adding tests or include_str! reads to the crate"
  ],
  "authorized_actions": "Review, probes and case files; posting the case comment by the front office.",
  "authorized_tools": "git read, cargo, gh read, run_mutant.py.",
  "budget": "One round.",
  "capabilities": "Fresh agent contexts; separate detached worktrees; bounded unsandboxed local execution; gh read; remote write by the front office only.",
  "case_id": "wesley-pr1130-r6",
  "evidence_locations": "holmes/, watson/, moriarty/, blind_pass/, checker/, evidence/case/source/ in the case store; filed to baker-street/pr-1130 round-3/",
  "execution": "Local macOS host, cargo 1.100.1 (Homebrew), no sandbox. Deliberate faults through scripts/run_mutant.py.",
  "filed_as": "round 3 on evidence branch baker-street/pr-1130 (directory round-3).",
  "phase": "Issue",
  "plain": true,
  "prior_case": {
    "case_id": "wesley-pr1130-r4",
    "reviewed_head": "9d739797cc3ad0f8ab603abc8055494f3a407575"
  },
  "requested_decision": "Is this pull request, at head fe7807f09dfb15ae34a480688380563884142876, ready to merge into main as the resolution of #1120 and #1131?",
  "review_basis": "FULL",
  "review_basis_reason": "The delta from 9d739797 includes an unrelated main merge (#1104); the pull request range origin/main...fe7807f0 was examined in full.",
  "review_series": "github:flyingrobots/wesley/pull/1130",
  "round": 3,
  "round_budget": 3,
  "round_budget_note": "Round 3 is within the recorded budget of 3. No CRITICAL or HIGH finding was open from round 2. The owner explicitly authorized this round. A stopped attempt at 7dab12f6 (wesley-pr1130-r5) issued no verdict, was never filed and was not read.",
  "scope": "The whole range origin/main...fe7807f0; prior findings F-1 to F-11 checked anew by Holmes. Exclusions: other crates' fixture reads; #1104's changes except where they interact; publication; #1114 beyond the body's merge claim.",
  "sealed_basis": {
    "base_and_merge_base": "evidence/case/source/origin-main.txt and merge-base.txt",
    "dirty_inputs": "NONE; detached worktrees created clean at the head",
    "head": "fe7807f09dfb15ae34a480688380563884142876",
    "repository": "github.com/flyingrobots/wesley"
  },
  "separation": "Holmes, Watson, Moriarty and a fresh blind code pass ran concurrently in fresh contexts with separate worktrees and write directories; shared host, Git object store and Cargo cache. Only Holmes received the prior case. The blind pass received only the candidate, issues #1120 and #1131 and repository instructions. Watson's first read saw issue #1142, which summarizes round-2 findings F-7, F-8, F-10, F-11. The front office made the comment-only head commit fe7807f0 as the finishing worker and did not author the rest of the change.",
  "stateful_code_review": "Not applicable: no polling, retries, saved evidence, readiness decisions or recovery commands in the changed code. The archive-identity question was covered by Moriarty M-A-2 and the blind pass.",
  "target": "Pull request flyingrobots/wesley#1130, 'fix(cli-canon): build the crate tests from the packaged crate', author flyingrobots, draft. Issues #1120 and #1131.",
  "tier": "standard",
  "tier_reason": "The change adds an xtask gate and alters what cargo xtask preflight proves.",
  "timestamp": "2026-12-10 UTC (sources retrieved per evidence/case/source/retrieved-at.txt)",
  "write_directory": "~/.local/state/baker-street/cases/wesley-pr1130-r6 (case store, outside the subject)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 16
- INFORMATIONAL: 2
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-9",
  "F-12",
  "F-13",
  "F-15",
  "F-18"
]
```

## Findings

```json
[
  {
    "acceptance_basis": "Repaired; verified by execution at this head.",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "No automated test for the fix (round 1). Repaired by the packaged-tests gate; cost clause met at this head (Holmes).",
    "round_raised": 1,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Filed as #1136; no contract violated.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "jsonschema stays a dev-dependency of the package though only the excluded schema test uses it; compiled for nothing in every gate run and downstream build (Holmes; blind pass B-F-1).",
    "round_raised": 1,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md",
      "blind_pass/BLIND_PASS.md B-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "No adverse consequence.",
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Unchanged from round 2.",
    "round_raised": 1,
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/case/source/prior-round-2-case.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Repaired and verified at this head.",
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-4",
    "mechanism": "Added time not stated against the preflight budget. Repaired: Cost section; hosted gate step 31.1 s at this head.",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md E5"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Repaired and verified by mutant at this head.",
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "No test noticed the gate ignoring cargo test's exit status. Repaired: documentation-example integration test, red under mutant packaged-tests-ignores-cargo-test-exit-status (Holmes M1, blind pass).",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md M1",
      "blind_pass/BLIND_PASS.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Repaired at this head.",
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "Invariant overclaimed every packaged target. Repaired: reworded.",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "Filed as #1142.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "An interrupted run leaves its scratch build in $TMPDIR, undocumented in docs/ci.md (also Watson W-F-2).",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md",
      "watson/WATSON_FIRST.md W-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Filed as #1142; fails closed.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "The scratch-inside-workspace refusal works (Moriarty M-A-11) but has no test (blind pass B-F-3).",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "moriarty/MORIARTY.md M-A-11",
      "blind_pass/BLIND_PASS.md B-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "A documentation claim false at the head violates acceptance criterion 4; a contributor could trust the gate to catch any outside read. Repair is one clause (R-5). Closing the gap itself (dep-info check or sandboxed build) is an optional follow-up, not required.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-9",
    "mechanism": "A path that climbs above the workspace root (or an absolute path to a file on the runner) still reaches a file outside the archive; no finite unpack depth closes it. Round 2 accepted it as INFORMATIONAL because a preceding sentence was taken to qualify the docs claim. Re-examined at this head (checker, erratum CE-1): docs/ci.md L97 says without qualification that the step 'fails when a test or documentation example reads a file that the archive does not hold', which is false for those paths. The gate's behaviour itself is within #1131's scope (paths that stay in the workspace) and the body discloses the limit.",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "repo:docs/ci.md#L97@fe7807f09dfb15ae34a480688380563884142876",
      "checker/DECISION_CHECK.md",
      "evidence/case/source/pr-1130-author-comment-7579551381.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "INFERENCE"
    ],
    "decision_relevance": "Filed as #1142.",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "Two gates from two trees sharing one target directory could read each other's archive. Not reproduced (Moriarty M-A-10, 11 of 11 passed); two-tree form not attempted.",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "moriarty/MORIARTY.md M-A-10"
    ],
    "status": "HYPOTHESIS"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Filed as #1142.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "Gate failure prints couldn't read with no remedy and nothing until the captured build finishes.",
    "round_raised": 2,
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Violates a recorded binding contract (acceptance criterion 3), adverse-consequence rule (a). Holmes proposed FOLLOW_UP; the front office and Watson recall rule REQUIRED_REPAIR because the standard admits no new violation.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-12",
    "local": "H-F-1",
    "mechanism": "xtask/src/packaged_tests.rs removes its scratch directory only through tempfile::TempDir's Drop, which ignores a removal error. docs/rust-standard.md section 13: 'Drop is not relied on for anything that can fail.' New code; AGENTS.md binds new code to the standard from its first commit. Trigger: removal fails -> contributor's $TMPDIR -> about 0.5 GB left without any message. The verdict is unaffected.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/packaged_tests.rs#L51-L96@fe7807f09dfb15ae34a480688380563884142876",
      "repo:docs/rust-standard.md#L202@fe7807f09dfb15ae34a480688380563884142876",
      "holmes/HOLMES.md H-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Violates a recorded binding contract (acceptance criterion 3), adverse-consequence rule (a). The blind pass proposed FOLLOW_UP; ruled REQUIRED_REPAIR as for F-12.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-13",
    "local": "B-F-2",
    "mechanism": "xtask/tests/packaged_tests.rs runs the xtask binary, which spawns tar and cargo, without the test verifying they are present. docs/testing-standard.md rule 8: 'No dependence on a tool the harness did not verify is present.' New tests. Trigger: tar missing -> the tests fail with a spawn error inside the transcript of an unrelated-looking assertion; they cannot pass falsely.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "repo:xtask/tests/packaged_tests.rs@fe7807f09dfb15ae34a480688380563884142876",
      "repo:docs/testing-standard.md#L164@fe7807f09dfb15ae34a480688380563884142876",
      "blind_pass/BLIND_PASS.md B-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "No contract names this; disclosed in the body. Same remedy family as F-11 (#1142).",
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "local": "M-F-1, W-F-4",
    "mechanism": "The gate counts only tests run from the archive; a test dropped from the package with exclude (the precedent this PR sets) is noticed only through Cargo's warning, and the couldn't read failure gives no remedy.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "moriarty/MORIARTY.md M-F-1",
      "watson/WATSON_FIRST.md W-F-4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "No false claim about the code at fe7807f0 itself, but any repair commit for F-9, F-12, F-13 or F-18 makes the body's commits and test counts false (acceptance criterion 4); required with them (R-3; checker recheck).",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-15",
    "local": "W-F-1",
    "mechanism": "PR body evidence, timings and checklist date to 7dab12f6 and do not mention the main merge bcaf2735 or the head. Hosted checks are green at the head.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "watson/WATSON_FIRST.md W-F-1",
      "evidence/case/source/pr-1130-body.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "AGENTS.md requires the page that describes the behavior to change; docs/ci.md did.",
    "disposition": "FOLLOW_UP",
    "id": "F-16",
    "local": "W-F-3",
    "mechanism": "CONTRIBUTING.md and docs/architecture.md do not list the new preflight step; those lists were already incomplete. docs/ci.md, the page that describes preflight's steps, does.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "watson/WATSON_FIRST.md W-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Same ruling as F-12 and F-13 (RUL-2), applied consistently (checker). Precedent elsewhere in xtask is pre-existing debt and stays out of this pull request.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-18",
    "local": "checker (from blind pass 'not raised' note)",
    "mechanism": "xtask/src/packaged_tests.rs stringifies io and parse errors where they occur (Error::Usage(format!(..{source})) at L52, L65, L151, L176 and L191; erratum CE-5), which docs/rust-standard.md 9.4 forbids ('Preserve sources. Never stringify an error early'). New code; the rest of xtask does the same, but the standard exempts no existing code and new code complies from its first commit. crate::Error has no variant that holds a source, so compliance needs one that does (R-4); 9.4 applies to the facade type too.",
    "round_raised": 3,
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/packaged_tests.rs@fe7807f09dfb15ae34a480688380563884142876",
      "repo:docs/rust-standard.md#L169-L173@fe7807f09dfb15ae34a480688380563884142876",
      "checker/DECISION_CHECK.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "No adverse consequence identified.",
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-17",
    "local": "W-F-5, W-F-6, W-F-7, Moriarty note",
    "mechanism": "README links the schema on main; body does not say why package_archives.rs was not reused; testing-standard rule 19 does not name the gate; docs/ci.md says the step fails when no test ran, while the code fails when none passed (true but incomplete).",
    "round_raised": 3,
    "severity": "INFORMATIONAL",
    "sources": [
      "watson/WATSON_FIRST.md",
      "moriarty/MORIARTY.md"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "id": "RUL-1",
    "ruling": "#1120 met (Holmes, Moriarty M-A-12, blind pass). #1131 Acceptance 1 to 3 met at the head (gate passes with 17 tests; the issue's schema mutant killed by three roles; Cost section states the time). Documentation-example edge tested and calibrated. Scratch-inside-workspace failure mode handled, untested (F-8).",
    "subject": "Acceptance of #1120 and #1131"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "id": "RUL-2",
    "ruling": "Both investigators proposed FOLLOW_UP. AGENTS.md makes docs/rust-standard.md and docs/testing-standard.md binding on new code from its first commit, and neither ledger lists these rules as inherited debt. A confirmed violation by this pull request's own new code meets adverse-consequence rule (a). REQUIRED_REPAIR, LOW. Watson recall agrees.",
    "subject": "F-12 and F-13 disposition"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "id": "RUL-3",
    "ruling": "This is round 2's F-9. The checker judged the author's reasoning: right that no unpack depth closes it, wrong that nothing could (a dep-info check or a sandboxed build might; unverified). Leaving the gate as it is and unfiled is sound for this decision: #1131 covers paths that stay in the workspace and the body discloses the limit. The docs/ci.md L97 sentence that overclaims is a required one-clause repair (F-9, R-5).",
    "subject": "Planted file above the workspace root (superseded first draft: 'not raised by any investigator'; erratum CE-1)"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "id": "RUL-5",
    "ruling": "Accepted. RUL-2 applies to every confirmed violation of a binding standard by this pull request's new code that the pull request can repair within its own code: F-12, F-13 and F-18. Pre-existing xtask code with the same pattern is outside this change.",
    "subject": "Consistency of RUL-2 (checker)"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "id": "RUL-4",
    "ruling": "Coverage note, not a finding: for this layout it behaves as the real code; the extra crates/ level has no test of its own. Follow-up idea recorded (W-P).",
    "subject": "Surviving mutant packaged-tests-drops-crate-depth"
  }
]
```

## Path to READY

```json
[
  "F-9",
  "F-12",
  "F-13",
  "F-18",
  "F-15"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-7",
  "F-8",
  "F-10",
  "F-11",
  "F-14",
  "F-16"
]
```

## Probe triage

```json
[
  {
    "destination": "Existing tests in xtask/tests/packaged_tests.rs already kill them",
    "disposition": "PROMOTE",
    "id": "P-1",
    "probe": "Mutants packaged-tests-ignores-cargo-test-exit-status, packaged-tests-drops-build-dir-env, packaged-tests-unpacks-at-scratch-root",
    "validation": "VALIDATED by kills at this head (Holmes M1, Moriarty, blind pass)."
  },
  {
    "destination": "Evidence branch round-3",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "probe": "Acceptance mutants canon-vectors-includes-repository-schema, cli-canon-fix-reverted, cli-canon-doc-example-reads-repository-schema; controls and timings; Holmes faulty M2",
    "validation": "N/A"
  },
  {
    "destination": "Integration test under #1142 (F-8)",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "probe": "TMPDIR inside the workspace (Moriarty M-A-11)",
    "validation": "PROPOSED, FOLLOW_UP"
  },
  {
    "destination": "Follow-up idea under #1142; archive if no stand-in kills it",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "probe": "Mutant packaged-tests-drops-crate-depth (survived)",
    "validation": "PROPOSED, FOLLOW_UP"
  },
  {
    "destination": "Evidence branch round-3; feeds the stress test #1142 asks for (F-10)",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "probe": "Shared-target race runs (Moriarty M-A-10)",
    "validation": "N/A (checker: archive until a suite exists)"
  }
]
```

## Coverage matrix

```json
[
  {
    "attempt": "Moriarty M-A-2 (build dir in environment), M-A-10 (shared target race, 11 runs); blind pass packaged-file location",
    "behavior": "Archive identity: the gate tests the archive of the tree it ran in",
    "finding": "F-10",
    "result": "NOT_REPRODUCED"
  },
  {
    "attempt": "N/A",
    "behavior": "Polling, retries, saved evidence, recovery commands",
    "finding": "N/A",
    "result": "N/A: none in the changed code"
  },
  {
    "attempt": "cargo xtask preflight at the head (Holmes E4, blind pass); hosted checks",
    "behavior": "Repository conventions",
    "finding": "N/A",
    "result": "Exit 0; nine hosted checks pass"
  }
]
```

## Notes

```json
{
  "coverage_limits": [
    "One macOS host, cargo 1.100.1 (Homebrew); Linux through the hosted log only; Windows and rustup hosts not tested.",
    "F-7, F-8, F-10, F-11 not re-executed; gate source unchanged since 9d739797.",
    "#1114 tests on a merged tree not run; legacy merge-tree only.",
    "Two-tree form of F-10, --allow-dirty with untracked files, older Cargo (MSRV) not attempted.",
    "No formal GitHub review: the filing account is the pull request's author (HTTP 422)."
  ],
  "evidence_withheld": "Build outputs (holmes/target*, moriarty and blind_pass target directories, run_mutant fair copies) are not filed; they remain in the case store.",
  "repairs": [
    {
      "acceptance": "Unit tests green; red shown against the ignoring form; preflight passes.",
      "edit": "Close the scratch directory explicitly with TempDir::close() and report its error naming the path; a failed run keeps its own error and also prints the removal error. Whether a passing run whose removal fails also fails the gate is the implementer's choice: section 13 needs only that the error is not lost (checker). Unit tests on a pure decision function, one red against today's ignore-the-removal behaviour. One line in docs/ci.md; CHANGELOG clause.",
      "findings": [
        "F-12"
      ],
      "id": "R-1",
      "local": "W-R-1",
      "scope": "THIS_CHANGE",
      "type": "CODE",
      "validation": "PROPOSED"
    },
    {
      "acceptance": "Missing tool named; the three existing tests unchanged and green.",
      "edit": "The integration tests verify tar and cargo are present (spawn --version) before running the command, failing with a message that names the missing tool. A test with a PATH lacking the tool shows the message; red against a stub that always reports present.",
      "findings": [
        "F-13"
      ],
      "id": "R-2",
      "local": "W-R-2",
      "scope": "THIS_CHANGE",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "acceptance": "Every changed claim checked against the repaired head.",
      "edit": "Bring the body's commits, test counts, red evidence and checklist to the repaired head; mention the main merge.",
      "findings": [
        "F-15"
      ],
      "id": "R-3",
      "local": "W-R-3",
      "required": "Yes, once R-1, R-2, R-4 or R-5 lands (checker): the body's commits and test counts become false.",
      "scope": "THIS_CHANGE",
      "type": "PR_BODY",
      "validation": "PROPOSED"
    },
    {
      "acceptance": "Unit test green after red shown first; messages unchanged in substance; preflight passes.",
      "edit": "Add one crate::Error variant that carries a context message and the source (for example Box<dyn std::error::Error + Send + Sync>), returned by std::error::Error::source, and use it at the five places in xtask/src/packaged_tests.rs that stringify a source. Other xtask modules are not changed. A unit test asserts the source is reachable from the crate::Error the module returns, red against today's Usage(String) form.",
      "findings": [
        "F-18"
      ],
      "id": "R-4",
      "scope": "THIS_CHANGE",
      "type": "CODE",
      "validation": "PROPOSED"
    },
    {
      "acceptance": "The sentence matches the code and the disclosed limit.",
      "edit": "docs/ci.md L97: say the step fails when a test or documentation example among the targets plain cargo test builds reads, through a path that stays in the workspace, a file the archive does not hold, and that a path climbing above the workspace root or an absolute path can still reach a file outside the archive; say 'when no test passed'.",
      "findings": [
        "F-9",
        "F-17"
      ],
      "id": "R-5",
      "scope": "THIS_CHANGE",
      "type": "DOC",
      "validation": "PROPOSED"
    }
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

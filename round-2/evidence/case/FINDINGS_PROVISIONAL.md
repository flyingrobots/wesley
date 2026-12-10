<!-- case-input-sha256: 122265043ac2b353bc3a4723e2f6f62193d8f509198b8a50236bf45a2203f57a -->

# Provisional findings

## Findings

```json
[
  {
    "acceptance_basis": "Repaired at 9d739797, except one clause of round 1's R-1 acceptance (the added time stated against the preflight budget), which stays open as F-4. The rest verified by execution in this case. Not WITHDRAWN: the round 1 finding was correct at 36822211 (erratum CE-1).",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "None at this head.",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "Round 1: the bug fix shipped no automated test, so a later compile-time read outside the crate by a packaged target would pass every gate. Rechecked at the head: cargo xtask packaged-tests now packages the crate, unpacks it outside the workspace and runs cargo test there; preflight runs it; it fails on the unfixed crate (four couldn't read errors) and on the #1131 mutant, and passes at the head with 17 tests. The PR body declares the test was added after the fix and shows its red out of history.",
    "round_raised": 1,
    "severity": "LOW",
    "sources": [
      "evidence/holmes (E2, E3, E3c, E11, E12)",
      "evidence/moriarty (M-A-1, M-A-2, M-A-15)",
      "repo:xtask/src/preflight.rs@9d739797cc3ad0f8ab603abc8055494f3a407575"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "None: no acceptance criterion requires a minimal dev-dependency set; #1136 is filed.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The packaged manifest still declares the jsonschema dev-dependency, used only by the excluded tests/repository_schema.rs, so cargo test from the archive and the new gate compile it for nothing (86 packages compiled in total in Holmes E9; round 1 counted 48 of them as present only because of jsonschema, not recounted here). Now disclosed in the PR body and tracked by #1136.",
    "round_raised": 1,
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-cli-canon/Cargo.toml#L23-L25@9d739797cc3ad0f8ab603abc8055494f3a407575",
      "evidence/holmes (E9)",
      "evidence/case/source/issue-1136.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "No wrong action identified for any audience.",
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Small wording points. At the head the packaging warning is explained in docs/ci.md (that sub-point repaired); CHANGELOG still says 'The qw digest fixture moved' for two files; the README links the schema on main.",
    "round_raised": 1,
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:CHANGELOG.md@9d739797cc3ad0f8ab603abc8055494f3a407575",
      "repo:crates/wesley-cli-canon/README.md@9d739797cc3ad0f8ab603abc8055494f3a407575"
    ],
    "status": "CONFIRMED"
  },
  {
    "adverse_consequence": "Clause (a): recorded acceptance criterion #1131 Acceptance 3.",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "#1131 Acceptance 3.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-4",
    "impact": "The maintainer deciding the merge cannot check #1131 Acceptance 3 from the pull request.",
    "lineage": "Also the unmet cost clause of round 1's R-1 acceptance for F-1 (erratum CE-1).",
    "local_ids": [
      "H-F-2",
      "W-F-1",
      "W-F-2"
    ],
    "mechanism": "Issue #1131 Acceptance 3 asks that the gate's added time be measured and stated in the pull request 'against the 10 minute preflight budget in docs/testing-standard.md rule 9'. The body says only that the fresh build compiles the dependencies each time, 'about 28 seconds on the author's machine', with no budget, no preflight total and no integration-test cost. Measured here: the step took 30 s of a 174 s local preflight (Holmes E11) and 30.4 s in the hosted job at the head (Moriarty M-A-15); the integration tests add about 1 to 6 s.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "evidence/case/source/issue-1131.json",
      "evidence/case/source/pr-1130-body.md (Failure modes)",
      "evidence/holmes (E1, E11)",
      "evidence/moriarty/ci-preflight-excerpt.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "adverse_consequence": "Clause (a): #1131 Test plan edge 'a documentation example that includes a file outside the crate' is neither tested nor shown.",
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "#1131 Test plan.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-5",
    "impact": "A later edit weakens the exit check -> every xtask test stays green -> contributors and the maintainer read a green preflight while a packaged documentation example cannot compile from the archive (the #1120 defect).",
    "local_ids": [
      "M-F-2"
    ],
    "mechanism": "No test fails if the gate stops checking cargo test's exit status. Both integration tests use a compile error in a test target, which leaves no result line, so the zero-tests refusal fails the run anyway. On the real crate a documentation example that reads outside the crate fails after 16 tests passed (Moriarty M-A-3), so only the exit status catches it. With the exit check dropped (mutant packaged-tests-ignores-cargo-test-exit-status), all 8 xtask tests pass and the gate passes a stand-in documentation example that cannot compile (exit 0, '1 tests passed'). Issue #1131's Test plan names this edge; the PR neither tests it nor shows a run of it. The head itself behaves correctly (Holmes E4, Moriarty M-A-3).",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "severity_rationale": "Judged by impact if triggered: the consequence is the #1120 defect class, which #1120 records as 'only cargo test from the .crate tarball fails'. Moriarty proposed MODERATE; preserved as a disagreement (ruling RUL-3).",
    "sources": [
      "evidence/moriarty (M-A-3, M-A-8; patch packaged-tests-ignores-cargo-test-exit-status.patch sha256 2db96ab7fce2c3624581a387e52fa617a043cd7fe18b02911cd96c2895c61244)",
      "evidence/holmes (E4)",
      "evidence/case/source/issue-1131.json (Test plan)"
    ],
    "status": "CONFIRMED"
  },
  {
    "adverse_consequence": "Clause (a): the recorded criterion that PR body claims are true of the head, read as a standing invariant; clause (b): the later contributor above.",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Truth of PR body claims.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "impact": "A maintainer or later contributor who adds a bench or a feature to the crate relies on preflight, as the stated invariant says they may, and a packaged target that cannot compile from the archive is published.",
    "local_ids": [
      "M-F-1",
      "M-F-6"
    ],
    "mechanism": "The PR body's 'Invariant affected' says every file that a packaged target of wesley-cli-canon reads at compile time is inside the package, 'and preflight proves it'. Plain cargo test builds neither bench targets nor non-default features: on a stand-in, a bench reading outside the crate passes the gate (exit 0) and fails cargo bench --no-run from the same archive; a feature-gated read passes too. The crate has no benches or features today. docs/ci.md and CHANGELOG scope the gate correctly to tests and the documentation example.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty (M-A-4, M-A-6)",
      "evidence/case/source/pr-1130-body.md (Invariant affected)",
      "repo:xtask/src/packaged_tests.rs#L85-L90@9d739797cc3ad0f8ab603abc8055494f3a407575"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "None: bounded disk use outside the repository, no wrong verdict.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "local_ids": [
      "H-F-1",
      "M-F-3"
    ],
    "mechanism": "An interrupted gate (Ctrl-C) leaves its scratch build in $TMPDIR: 85 MB at 5 s (Holmes E10), 362 MiB at about 15 s (Moriarty M-A-14), up to about 534 MB for a full build. Completed runs, passing or failing, remove it. Undisclosed.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes (E10)",
      "evidence/moriarty (M-A-14)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "None: no false pass follows.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "local_ids": [
      "H-F-3",
      "M-F-4"
    ],
    "mechanism": "Two gate behaviours lack a calibrated test: output_without_a_result_line_counts_no_tests was never shown red (disclosed in the body), and the scratch-inside-workspace refusal has no test (mutant survives all 8 xtask tests). Both paths fail closed without them: a compile failure fails on the exit status, and Cargo itself rejects a scratch directory inside this workspace.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes (E8b, E14)",
      "evidence/moriarty (M-A-9)"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Qualified in the preceding sentence; no wrong action identified.",
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "local_ids": [
      "H-F-4"
    ],
    "mechanism": "docs/ci.md says the gate 'fails when a test or documentation example reads a file that the archive does not hold'; absolute paths and paths climbing above the workspace root are not caught. The preceding sentence ('a path that climbs out of the crate and stays in the workspace finds nothing') and the PR body qualify it (erratum CE-6).",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/ci.md#L97@9d739797cc3ad0f8ab603abc8055494f3a407575"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "INFERENCE"
    ],
    "decision_relevance": "Not decision-critical: requires a shared target directory and overlapping runs. Watson proposed INVESTIGATE with follow-up scope (RUL-4).",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "local_ids": [
      "H-F-5",
      "M-F-5"
    ],
    "mechanism": "Two gate runs, or the two integration tests, sharing one target directory write the same .crate path between cargo package and tar, so one could unpack the other's archive. Five parallel repetitions of the integration tests under a shared target directory did not reproduce it; the two-tree form was not attempted.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes (E13)",
      "repo:xtask/src/packaged_tests.rs#L35-L49@9d739797cc3ad0f8ab603abc8055494f3a407575"
    ],
    "status": "HYPOTHESIS"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None: slower diagnosis, not a wrong merge.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "local_ids": [
      "W-F-3",
      "W-F-4",
      "W-F-5"
    ],
    "mechanism": "Console behaviour of the gate: no output while the captured cargo test builds (about 30 s); an outside-the-crate failure gives no remedy (move the file into the crate or exclude the test from the package) and its failing-command label is not runnable; a spawn failure points to --help (existing convention). Watson's erratum W-E-1: Cargo's error path is crate-relative and readable.",
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/packaged_tests.rs#L82-L97@9d739797cc3ad0f8ab603abc8055494f3a407575",
      "evidence/watson (WATSON_FIRST.md, WATSON_REPAIRS.md W-E-1)"
    ],
    "status": "CONFIRMED"
  }
]
```

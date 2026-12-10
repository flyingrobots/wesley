# Provisional adjudication, case wesley-pr1130-r6 (round 3, head fe7807f09dfb15ae34a480688380563884142876)

Front office, plain voice. Frozen first reports (SHA-256):

- holmes/HOLMES.md 24db8402de42c18dd089631049fa0c1e21bd34f0ddf16d51babe963afe8386d6
- watson/WATSON_FIRST.md f18750885a46332fd964841f339742a24081dff9b80d33f735c1f34a9bab92a7
- moriarty/MORIARTY.md 93ee54eacd1f2b80bd97de14c6240d1c6d094297dffe0c6ecb0e662728c192b3
- blind_pass/BLIND_PASS.md 936232c8af529518d385dc4f90c852dbf40fd923ea6b71b4d3b3bc8059f4ec58

CI at the head: all nine hosted checks pass (`gh pr checks 1130`, read 2026-12-10).

## Acceptance

- #1120 Acceptance: met (Holmes E-runs, Moriarty M-A-12, blind pass: 0+12+4+1 from the unpacked archive).
- #1131 Acceptance 1 to 3: met. Gate passes at head with 17 tests; the issue's schema mutant is killed (Holmes M2b, Moriarty, blind pass); the Cost section states the added time (Holmes; hosted step 31.1 s).
- #1131 Test plan edges: documentation-example edge now tested and the exit-status mutant killed by it (Holmes M1, blind pass). Scratch-inside-workspace known failure mode: handled and fails closed (Moriarty M-A-11), untested (prior F-8, blind B-F-3).

## Prior findings at this head (Holmes)

F-1, F-4, F-5, F-6 repaired. F-2 (unused jsonschema dev-dependency, #1136), F-7, F-8, F-10, F-11 (#1142) unchanged, FOLLOW_UP. F-3, F-9 ACCEPTED. No prior finding is CRITICAL or HIGH.

## New findings (provisional global IDs)

| ID | Local IDs | Mechanism | Severity | Status | Provisional disposition |
| --- | --- | --- | --- | --- | --- |
| F-12 | H-F-1 | The gate removes its scratch directory only through `tempfile::TempDir`'s `Drop`, which ignores a removal error. docs/rust-standard.md §13: "`Drop` is not relied on for anything that can fail." New code; AGENTS.md says new code complies from its first commit. Effect: a failed removal leaves about 0.5 GB in `$TMPDIR` silently; verdict unaffected. | LOW | CONFIRMED (SOURCE) | REQUIRED_REPAIR: violates a recorded binding contract (adverse-consequence rule (a)). Investigator proposed FOLLOW_UP. |
| F-13 | B-F-2 | xtask/tests/packaged_tests.rs runs the xtask binary, which spawns `tar` and `cargo`, without the test verifying they are present. docs/testing-standard.md rule 8: "No dependence on a tool the harness did not verify is present." New tests. Effect: a missing `tar` fails the tests with a spawn error buried in the transcript; cannot pass falsely. | LOW | CONFIRMED (SOURCE) | REQUIRED_REPAIR: violates a recorded binding contract (rule (a)). Investigator proposed FOLLOW_UP. |
| F-2 (again) | B-F-1 | jsonschema dev-dependency still compiled for nothing in the package. Same as prior F-2. | LOW | CONFIRMED | FOLLOW_UP (#1136) |
| F-8 (again) | B-F-3 | No test of the scratch-inside-workspace refusal. Same as prior F-8. | LOW | CONFIRMED | FOLLOW_UP (#1142) |
| F-14 | M-F-1, W-F-4 | The gate counts only tests that run from the archive; a test dropped from the package with `exclude` (the precedent this PR sets) is not noticed except by Cargo's warning, and the `couldn't read` failure gives no remedy, so a contributor could copy the precedent. | LOW | CONFIRMED (SOURCE) | FOLLOW_UP; no contract names this. |
| F-15 | W-F-1 | PR body evidence, timings and checklist date to 7dab12f6; the body does not mention the main merge (bcaf2735) or the head commit. Hosted preflight is now green at the head. | LOW | CONFIRMED (SOURCE) | FOLLOW_UP (PR_BODY); no wrong merge action now that CI is green at the head. |
| F-16 | W-F-2 | docs/ci.md does not say an interrupted run leaves a scratch build in `$TMPDIR` (part of F-7, #1142). | LOW | CONFIRMED | FOLLOW_UP (#1142) |
| F-17 | W-F-3 | CONTRIBUTING.md and docs/architecture.md do not list the new preflight step; these lists were already incomplete. | LOW | CONFIRMED | FOLLOW_UP |
| F-18 | W-F-5, W-F-6, W-F-7, Moriarty note on docs/ci.md "no test ran" vs code "no test passed" | README links the schema on main; body does not say why package_archives.rs was not reused; testing-standard rule 19 row does not name the gate; docs/ci.md wording is true but incomplete (an all-ignored run also fails). | INFORMATIONAL | CONFIRMED | ACCEPTED (no adverse consequence identified) |

Surviving mutant `packaged-tests-drops-crate-depth` (Moriarty): behaves the same as the real code for this layout; recorded as a coverage note, not a finding.

## Provisional decision

CHANGES_REQUIRED, path to READY: F-12, F-13. Both LOW, bounded, in this pull request's own new code.
